//! Typed DAG construction. The fixture adapter supplies a closed set of stages.
//! Parent keys are resolved before any decision about cached files.
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};

pub const CONTRACT: &str = "cligen-build-fixture-v1";
pub const NETWORKS: [&str; 2] = ["ghcn", "snotel"];
pub const HOURS: usize = 26;
pub const FIRST: i64 = 474767;
pub const MIB: u64 = 1 << 20;
pub fn sha(data: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(data))
}
pub fn digest(value: &Value) -> String {
    sha(serde_json::to_vec(value).unwrap())
}
pub fn valid_hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub id: String,
    pub fallbacks: Vec<String>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    schema: String,
    pub inputs: Vec<Source>,
    targets: Vec<Target>,
}

fn parts(id: &str) -> Result<(&str, &str)> {
    let fields: Vec<_> = id.split('/').collect();
    ensure!(
        fields.len() == 3
            && fields.iter().all(|s| !s.is_empty()
                && s.len() <= 48
                && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')),
        "invalid series ID {id}"
    );
    ensure!(
        NETWORKS.contains(&fields[0]) || fields[0] == "shared",
        "unknown scope {id}"
    );
    Ok((fields[0], fields[2]))
}
impl Snapshot {
    pub fn load(path: &Path) -> Result<Self> {
        let mut s: Self = serde_json::from_slice(&fs::read(path).context("read snapshot")?)?;
        ensure!(
            s.schema == CONTRACT,
            "unsupported snapshot schema, expected {CONTRACT}"
        );
        ensure!(
            !s.targets.is_empty() && s.inputs.len() <= 64,
            "fixture requires targets and at most 64 inputs"
        );
        s.inputs.sort_by(|a, b| a.id.cmp(&b.id));
        s.targets.sort_by(|a, b| a.id.cmp(&b.id));
        let mut paths = BTreeSet::new();
        let mut ids = BTreeSet::new();
        for f in &s.inputs {
            parts(&f.id)?;
            ensure!(
                ids.insert(&f.id) && paths.insert(&f.path),
                "duplicate input ID or path: {}",
                f.id
            );
            ensure!(
                !f.path.is_empty()
                    && Path::new(&f.path)
                        .components()
                        .all(|c| matches!(c, Component::Normal(_)))
                    && f.path.split('/').all(|p| !p.is_empty() && p != "."),
                "invalid input path {}",
                f.path
            );
            ensure!(
                valid_hash(&f.sha256) && (1..=65536).contains(&f.bytes),
                "invalid length or digest for {}",
                f.id
            );
        }
        let mut targets = BTreeSet::new();
        for t in &s.targets {
            let (network, var) = parts(&t.id)?;
            ensure!(
                network != "shared" && targets.insert(&t.id),
                "invalid or duplicate target {}",
                t.id
            );
            let mut seen = BTreeSet::new();
            for parent in std::iter::once(&t.id).chain(&t.fallbacks) {
                let (scope, field) = parts(parent)?;
                ensure!(
                    ids.contains(parent)
                        && seen.insert(parent)
                        && var == field
                        && (scope == network || scope == "shared"),
                    "missing, duplicate or incompatible input {parent} for {}",
                    t.id
                );
            }
        }
        Ok(s)
    }
    pub fn id(&self) -> String {
        digest(&json!(self))
    }
    pub fn graph(&self, networks: &[String]) -> Result<Graph> {
        let mut nodes = Vec::new();
        let targets: Vec<_> = self
            .targets
            .iter()
            .filter(|t| networks.contains(&t.id.split('/').next().unwrap().to_string()))
            .collect();
        let used: BTreeSet<_> = targets
            .iter()
            .flat_map(|t| std::iter::once(&t.id).chain(&t.fallbacks))
            .collect();
        for f in self.inputs.iter().filter(|s| used.contains(&s.id)) {
            nodes.push((Stage::Normalize, f.id.clone(), vec![], Some(f)));
        }
        for t in &targets {
            let parents = std::iter::once(&t.id)
                .chain(&t.fallbacks)
                .map(|id| format!("normalize/{id}"))
                .collect();
            nodes.push((Stage::Fill, t.id.clone(), parents, None));
        }
        for net in networks {
            let parents: Vec<_> = targets
                .iter()
                .filter(|t| t.id.starts_with(&format!("{net}/")))
                .map(|t| format!("fill/{}", t.id))
                .collect();
            ensure!(!parents.is_empty(), "no targets for {net}");
            nodes.push((Stage::Assemble, net.clone(), parents, None));
        }
        let mut graph = Graph::default();
        for (stage, part, parents, source) in nodes {
            graph.add(stage, part, parents, source)?;
        }
        Ok(graph)
    }
}

#[derive(Debug, Copy, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Normalize,
    Fill,
    Assemble,
}
impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Self::Normalize => "normalize",
            Self::Fill => "fill",
            Self::Assemble => "assemble",
        }
    }
    pub fn file(self) -> &'static str {
        if self == Self::Assemble {
            "climate.duckdb"
        } else {
            "part.parquet"
        }
    }
    pub fn budget(self) -> u64 {
        if self == Self::Assemble { 8 * MIB } else { MIB }
    }
}
#[derive(Clone)]
pub struct Node {
    pub id: String,
    pub stage: Stage,
    pub part: String,
    pub parents: Vec<usize>,
    pub material: Value,
    pub key: String,
}
#[derive(Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    index: BTreeMap<String, usize>,
}
impl Graph {
    fn add(
        &mut self,
        stage: Stage,
        part: String,
        parents: Vec<String>,
        source: Option<&Source>,
    ) -> Result<()> {
        let id = format!("{}/{part}", stage.name());
        ensure!(!self.index.contains_key(&id), "duplicate node {id}");
        let mut keys = BTreeMap::new();
        let mut indices = Vec::new();
        for dep in &parents {
            let i = *self
                .index
                .get(dep)
                .with_context(|| format!("{id}: cycle or unresolved parent {dep}"))?;
            ensure!(
                keys.insert(dep, &self.nodes[i].key).is_none(),
                "duplicate edge {dep}"
            );
            indices.push(i);
        }
        let inputs: Vec<_> = source
            .iter()
            .map(|s| json!({"id":s.id,"digest":s.sha256,"bytes":s.bytes}))
            .collect();
        let material = json!({
          "version":1,"stage":stage,"partition":part,"inputs":inputs,
          "configuration":digest(&json!({"first":FIRST,"hours":HOURS,"priority":parents})),
          "parents":keys.into_iter().map(|(id,key)|json!({"id":id,"key":key})).collect::<Vec<_>>(),
          "implementation":sha(concat!(include_str!("fixture.rs"),include_str!("graph.rs"),include_str!("../Cargo.lock"),"duckdb-v2.0.1-8d78114e90")),
          "output_contract":CONTRACT
        });
        self.index.insert(id.clone(), self.nodes.len());
        self.nodes.push(Node {
            id,
            stage,
            part,
            parents: indices,
            key: digest(&material),
            material,
        });
        Ok(())
    }
    pub fn lineage(&self, i: usize) -> BTreeMap<String, String> {
        let mut result = BTreeMap::new();
        let mut stack = vec![i];
        while let Some(index) = stack.pop() {
            let n = &self.nodes[index];
            if result.insert(n.id.clone(), n.key.clone()).is_none() {
                stack.extend(&n.parents);
            }
        }
        result
    }
    pub fn releases(&self) -> impl Iterator<Item = (usize, &Node)> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.stage == Stage::Assemble)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_graph() {
        let mut g = Graph::default();
        assert!(
            g.add(Stage::Fill, "a".into(), vec!["fill/a".into()], None)
                .is_err()
        );
        g.add(Stage::Normalize, "a".into(), vec![], None).unwrap();
        assert!(g.add(Stage::Normalize, "a".into(), vec![], None).is_err());
        assert!(
            g.add(Stage::Fill, "b".into(), vec!["normalize/a".into(); 2], None)
                .is_err()
        );
    }
}
