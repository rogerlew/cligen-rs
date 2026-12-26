//! Stage a complete typed climate before publishing any member. Preserve
//! overwritten destinations until the last no-replace rename succeeds.
use super::*;
use quality::report::{Identity, QualityReport};

pub(super) fn pretty(value: &impl serde::Serialize) -> Result<Vec<u8>, RunspecError> {
    let mut bytes =
        serde_json::to_vec_pretty(value).map_err(|e| invalid("serialization", &e.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

enum Product {
    Text,
    Parquet,
    Provenance,
    Quality,
}

impl PreparedRun {
    fn climate_quality<P: parquet_output::Envelope>(
        &self,
        c: &GeneratedClimateV2<P>,
        table: &quality::intake::CliTable,
    ) -> Result<QualityReport<P>, RunspecError> {
        // The v2 envelope validator also validates the entire post-hoc metrics
        // vector. Attach run-only observations after validating those counters.
        let mut metrics = quality::compute_report_from_table(
            &c.legacy_cli,
            table,
            &self.station,
            &self.station_provenance.legacy_source_sha256,
            None,
            None,
        )
        .map_err(RunspecError::Quality)?;
        quality::report::validate_process_counts(
            &c.process,
            &metrics,
            self.qc_filter == QcFilter::Off,
        )
        .map_err(RunspecError::Quality)?;
        if let Some(group) = &mut metrics.par_convergence {
            group.observed_passthrough = Some(self.generation_profile.is_mapped())
        }
        Ok(QualityReport {
            quality_report_schema_version: if self.hourly.is_some() {
                7
            } else if self.generation_profile.is_stochastic_parquet() {
                6
            } else if self.generation_profile.burns_k10() {
                5
            } else {
                3
            },
            metrics_version: metrics.metrics_version,
            identity: Identity {
                content: metrics.identity.content,
                provenance: Some(c.provenance.clone()),
            },
            par_convergence: metrics.par_convergence,
            interannual: metrics.interannual,
            covariation: metrics.covariation,
            tails: metrics.tails,
            process: Some(c.process.clone()),
        })
    }

    pub(super) fn publish_climate(&self) -> Result<(), RunspecError> {
        self.validate_output_snapshot()?;
        self.check_overwrite()?;
        let paths = self.transaction_paths()?;
        let _lock = OutputLock::acquire(&self.output_path)?;
        if self.resolved_profile.is_stochastic_parquet() {
            let (climate, table) = self.stochastic_projection()?;
            self.stage_climate(paths, climate, table)
        } else {
            let (climate, table) = self.generate_projection()?;
            self.stage_climate(paths, climate, table)
        }
    }

    fn stage_climate<P: parquet_output::Envelope>(
        &self,
        paths: Vec<(Product, PathBuf)>,
        climate: GeneratedClimateV2<P>,
        table: quality::intake::CliTable,
    ) -> Result<(), RunspecError> {
        let mut staged = Vec::new();
        for (product, path) in paths {
            let replace =
                self.overwrite || matches!(product, Product::Provenance | Product::Quality);
            let (entry, file) = Staged::create(&path, replace)?;
            match product {
                Product::Text => entry.write(file, climate.legacy_cli.as_bytes())?,
                Product::Provenance => entry.write(file, &pretty(&climate.provenance)?)?,
                Product::Quality => {
                    entry.write(file, &pretty(&self.climate_quality(&climate, &table)?)?)?
                }
                Product::Parquet => {
                    let air = self.hourly.as_ref().map(|h| h.air.as_slice());
                    parquet_output::write_climate(file, &climate, air)
                        .map_err(RunspecError::Parquet)?;
                    let (decoded, samples) =
                        parquet_output::read_climate::<P>(&entry.stage, air.is_some())
                            .map_err(RunspecError::Parquet)?;
                    if samples != air.unwrap_or_default()
                        || decoded.rows != climate.rows
                        || decoded.header != climate.header
                        || decoded.provenance != climate.provenance.embedded()
                    {
                        return Err(invalid("output.parquet", "staged readback mismatch"));
                    }
                }
            }
            staged.push(entry);
        }
        publish(&mut staged)
    }

    fn transaction_paths(&self) -> Result<Vec<(Product, PathBuf)>, RunspecError> {
        let mut destinations = vec![
            (Product::Text, self.output_path.clone()),
            (
                Product::Parquet,
                self.parquet_path.clone().expect("required parquet"),
            ),
            (Product::Provenance, self.provenance_sidecar_path()),
        ];
        if self.quality {
            destinations.push((Product::Quality, self.quality_sidecar_path()));
        }
        let mut paths = vec![(
            "output.lock",
            output_lock_path(&destination_identity(&self.output_path)?)?,
        )];
        for (_, path) in &destinations {
            let stage = companion_staging_path(path)?;
            let backup = backup_path(path)?;
            reject_existing_staging(&stage)?;
            reject_existing_staging(&backup)?;
            if let Ok(meta) = fs::symlink_metadata(path) {
                if !meta.is_file() {
                    return Err(invalid("output", "expected regular file destination"));
                }
            }
            paths.extend([
                ("output", path.clone()),
                ("stage", stage),
                ("backup", backup),
            ]);
        }
        paths.extend(self.input_paths.iter().cloned().map(|p| ("input", p)));
        validate_unique_destinations(&paths)?;
        #[cfg(any(unix, windows))]
        reject_hardlinks(&paths)?;
        Ok(destinations)
    }
}

#[cfg(any(unix, windows))]
fn reject_hardlinks(paths: &[(&str, PathBuf)]) -> Result<(), RunspecError> {
    let mut seen = std::collections::HashSet::new();
    for (_, path) in paths {
        #[cfg(unix)]
        let identity = fs::metadata(path).map(|m| {
            use std::os::unix::fs::MetadataExt;
            (m.dev(), m.ino())
        });
        // Keep the NTFS identities live together until preflight is complete.
        #[cfg(windows)]
        let identity = same_file::Handle::from_path(path);
        match identity {
            Ok(id) => {
                if !seen.insert(id) {
                    return Err(invalid(
                        "output",
                        "hard link aliases another input or destination",
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(output_error(path, e)),
        }
    }
    Ok(())
}

fn backup_path(path: &Path) -> Result<PathBuf, RunspecError> {
    let mut name = companion_staging_path(path)?.into_os_string();
    name.push(".backup");
    Ok(name.into())
}

struct Staged {
    dest: PathBuf,
    stage: PathBuf,
    backup: PathBuf,
    replace: bool,
    saved: bool,
    installed: bool,
}
impl Staged {
    fn create(path: &Path, replace: bool) -> Result<(Self, File), RunspecError> {
        let stage = companion_staging_path(path)?;
        let backup = backup_path(path)?;
        let file = File::create_new(&stage).map_err(|e| output_error(&stage, e))?;
        Ok((
            Self {
                dest: path.to_owned(),
                stage,
                backup,
                replace,
                saved: false,
                installed: false,
            },
            file,
        ))
    }
    fn write(&self, mut file: File, bytes: &[u8]) -> Result<(), RunspecError> {
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|e| output_error(&self.stage, e))?;
        drop(file);
        if fs::read(&self.stage).map_err(|e| output_error(&self.stage, e))? != bytes {
            return Err(invalid("output", "staged bytes mismatch"));
        }
        Ok(())
    }
    fn install(&mut self) -> Result<(), RunspecError> {
        if self.replace
            && self
                .dest
                .try_exists()
                .map_err(|e| output_error(&self.dest, e))?
        {
            parquet_output::publish_staging(&self.dest, &self.backup, false)
                .map_err(RunspecError::Parquet)?;
            self.saved = true;
        }
        parquet_output::publish_staging(&self.stage, &self.dest, false)
            .map_err(RunspecError::Parquet)?;
        self.installed = true;
        Ok(())
    }
    fn restore(&self) -> Result<(), RunspecError> {
        if self.saved {
            fs::rename(&self.backup, &self.dest).map_err(|e| output_error(&self.backup, e))?;
        } else if self.installed {
            fs::remove_file(&self.dest).map_err(|e| output_error(&self.dest, e))?;
        }
        Ok(())
    }
}
impl Drop for Staged {
    fn drop(&mut self) {
        if !self.installed {
            let _ = fs::remove_file(&self.stage);
        }
    }
}
fn publish(entries: &mut [Staged]) -> Result<(), RunspecError> {
    for entry in entries.iter_mut() {
        if let Err(error) = entry.install() {
            let mut result = Err(error);
            for prior in entries.iter().rev() {
                if let Err(e) = prior.restore() {
                    result = Err(e)
                }
            }
            return result;
        }
    }
    for entry in entries {
        if entry.saved {
            // The set is committed. A cleanup failure must not invite a retry
            // that assumes the prior destinations are still installed.
            if let Err(error) = fs::remove_file(&entry.backup) {
                eprintln!(
                    "cligen: published climate, retained backup {}: {error}",
                    entry.backup.display()
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stage_write_failure_discards_pending_set() {
        let dir = std::env::temp_dir().join(format!("cligen-a4a-stage-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("prior");
        fs::write(&path, "old").unwrap();
        {
            let (first, file) = Staged::create(&path, true).unwrap();
            first.write(file, b"replacement").unwrap();
            let (second, file) = Staged::create(&dir.join("next"), false).unwrap();
            drop(file);
            let read_only = File::open(&second.stage).unwrap();
            assert!(second.write(read_only, b"new").is_err());
        }
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn late_rename_failure_restores_old_and_removes_new() {
        let dir = std::env::temp_dir().join(format!("cligen-a3-rollback-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut entries = Vec::new();
        for name in ["replace", "new", "last"] {
            let path = dir.join(name);
            if name != "new" {
                fs::write(&path, "old").unwrap();
            }
            let (entry, mut file) = Staged::create(&path, true).unwrap();
            file.write_all(b"updated").unwrap();
            entries.push(entry);
        }
        // Lose the last stage after staging, forcing failure after its backup.
        fs::remove_file(&entries[2].stage).unwrap();
        assert!(publish(&mut entries).is_err());
        drop(entries);
        for name in ["replace", "last"] {
            assert_eq!(fs::read(dir.join(name)).unwrap(), b"old");
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn generator_seeds_do_not_depend_on_label_target_or_humidity() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let fixtures = root.join("docs/work-packages/20261223-a3-observed-parquet/artifacts");
        let run = |spec: String| {
            let yaml = spec.replace(
                "station.par",
                root.join("fixtures/mt-wilson-ca/ca046006.par")
                    .to_str()
                    .unwrap(),
            );
            let run = RunspecDocument::parse(&yaml)
                .unwrap()
                .resolve(&fixtures.join("inputs"))
                .unwrap();
            let generated = run.generate_output().unwrap();
            let climate = run.generate_climate_v2().unwrap();
            (generated, climate)
        };
        let sample = fs::read_to_string(fixtures.join("prism-vpd.yaml")).unwrap();
        let (baseline, original) = run(sample.clone());
        for variation in [
            sample.replace("observed_prism_800m", "unregistered"),
            sample.replace(
                "location: station",
                "location: {latitude_deg: -30, longitude_deg: 172, elevation_m: -3.5}",
            ),
            sample
                .replace("linear_vpd_v1", "daily_tdew_v1")
                .lines()
                .filter(|l| !l.contains("vpdmin_pa") && !l.contains("vpdmax_pa"))
                .collect::<Vec<_>>()
                .join("\n"),
            sample.replace("    tdew_c: tdmean\n", ""),
        ] {
            let (generated, climate) = run(variation);
            assert_eq!(baseline.final_seeds, generated.final_seeds);
            assert_eq!(baseline.rows, generated.rows);
            assert_eq!(baseline.process, generated.process);
            assert_ne!(
                original.provenance.effective_runspec_sha256,
                climate.provenance.effective_runspec_sha256
            );
            if climate.header.latitude_deg < 0. {
                assert_eq!(climate.header.elevation_m, -3.5);
                assert!(climate.legacy_cli.lines().nth(4).unwrap().contains(" -4 "));
            }
        }
    }
}
