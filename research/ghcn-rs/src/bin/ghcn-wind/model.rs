#[path = "hybrid.rs"]
mod hybrid;
use super::*;
use delaunator::{Point, triangulate};

#[derive(Clone, Copy, Default, Debug)]
struct Wind {
    s: f64,
    u: f64,
    v: f64,
}
impl Wind {
    fn from_uv(u: f64, v: f64) -> Self {
        Self {
            s: u.hypot(v),
            u,
            v,
        }
    }
    fn measured(s: f64, d: f64) -> Self {
        let (sin, cos) = d.to_radians().sin_cos();
        Self {
            s,
            u: -s * sin,
            v: -s * cos,
        }
    }
    fn bearing(self) -> f64 {
        (-self.u).atan2(-self.v).to_degrees().rem_euclid(360.)
    }
    fn direction(self) -> Option<f64> {
        (self.s > 0. && self.u.hypot(self.v) >= 0.1_f64.max(0.1 * self.s)).then(|| self.bearing())
    }
    fn plus(self, w: f64, x: Self) -> Self {
        Self {
            s: self.s + w * x.s,
            u: self.u + w * x.u,
            v: self.v + w * x.v,
        }
    }
    fn scale(self, w: f64) -> Self {
        Self::default().plus(w, self)
    }
}
struct Site {
    id: String,
    lat: f64,
    lon: f64,
    start: usize,
    end: usize,
    target: bool,
    tpi: f64,
    sx: [f64; 72],
    grid: Vec<Wind>,
    obs: Vec<Option<Wind>>,
}
fn shelter(sx: &[f64; 72], d: f64) -> f64 {
    let p = d.rem_euclid(360.) / 5.;
    let i = p.floor() as usize % 72;
    sx[i] + p.fract() * (sx[(i + 1) % 72] - sx[i])
}
impl Site {
    fn features(&self, w: Wind) -> [f64; 2] {
        let k = w.s.min(10.) * (w.s / 2.).min(1.);
        [
            k * (self.tpi / 50.).clamp(-1., 1.),
            k * (shelter(&self.sx, w.bearing()) / 10.).clamp(-1., 1.),
        ]
    }
    fn adjust(&self, w: Wind, beta: [f64; 2]) -> Wind {
        if w.s == 0. {
            return w;
        }
        let [a, b] = self.features(w);
        w.scale(1. + ((a * beta[0] + b * beta[1]) / w.s).clamp(-0.4, 0.4))
    }
}
// Each donor station contributes a mean squared loss, irrespective of length.
fn fit(sites: &[Site]) -> [f64; 2] {
    let (mut aa, mut ab, mut bb, mut ay, mut by) = (0., 0., 0., 0., 0.);
    for s in sites {
        let n = s.obs.iter().flatten().count() as f64;
        if n == 0. {
            continue;
        }
        for (&w, &obs) in s.grid.iter().zip(&s.obs) {
            if let Some(y) = obs {
                let [a, b] = s.features(w);
                aa += a * a / n;
                ab += a * b / n;
                bb += b * b / n;
                ay += a * (y.s - w.s) / n;
                by += b * (y.s - w.s) / n;
            }
        }
        aa += 0.1;
        bb += 0.1;
    }
    let det = aa * bb - ab * ab;
    if det <= 0. {
        [0.; 2]
    } else {
        [(bb * ay - ab * by) / det, (aa * by - ab * ay) / det]
    }
}

fn grid(dir: &Path, id: &str) -> Result<Vec<Wind>> {
    let f = read(&dir.join("cache").join(format!("{id}.parquet")))?;
    ensure!(
        f.height() == N
            && f.column("hour")?
                .i32()?
                .iter()
                .eq((START..START + N as i32).map(Some)),
        "calendar"
    );
    f.column("u")?
        .f64()?
        .iter()
        .zip(f.column("v")?.f64()?.iter())
        .map(|(u, v)| {
            let w = Wind::from_uv(u.context("u")?, v.context("v")?);
            ensure!(w.s < 150.);
            Ok(w)
        })
        .collect()
}
fn load(dir: &Path, gap: bool) -> Result<Vec<Site>> {
    let geo = fs::read_to_string(dir.join("cache/terrain"))?;
    let roles = fs::read_to_string(dir.join("roles"))?;
    ensure!(roles.lines().count() == 169 && geo.lines().count() == 169);
    let mut sites = Vec::new();
    for (line, row) in geo.lines().zip(roles.lines()) {
        let g: Vec<_> = line.split_whitespace().collect();
        let r: Vec<_> = row.split_whitespace().collect();
        ensure!(
            g.len() == 77
                && r.len() == 4
                && r[0] == g[0]
                && r[0].len() == 11
                && r[0].bytes().all(|c| c.is_ascii_alphanumeric())
        );
        let id = g[0].to_string();
        let start = r[1].parse::<i32>()? - START;
        let end = r[2].parse::<i32>()? - START + 1;
        ensure!(0 <= start && start < end && end <= N as i32 && matches!(r[3], "0" | "1"));
        let sx = g[5..]
            .iter()
            .map(|s| s.parse::<f64>())
            .collect::<std::result::Result<Vec<_>, _>>()?;
        ensure!(sx.iter().all(|v| v.abs() <= 90.));
        sites.push(Site {
            lat: g[1].parse()?,
            lon: g[2].parse()?,
            start: start as usize,
            end: end as usize,
            target: r[3] == "1",
            tpi: g[4].parse()?,
            sx: sx.try_into().unwrap(),
            grid: grid(dir, &id)?,
            obs: vec![None; N],
            id,
        });
    }
    ensure!(sites.windows(2).all(|s| s[0].id < s[1].id));
    let data = read(&dir.join("training.parquet"))?;
    let ids = data.column("station")?.str()?;
    let hours = data.column("hr")?.i32()?;
    let speed = data.column("speed")?.f64()?;
    let angle = data.column("bearing")?.f64()?;
    let mut j = 0;
    for i in 0..data.height() {
        let id = ids.get(i).context("station")?;
        while j < sites.len() && sites[j].id.as_str() < id {
            j += 1
        }
        let s = sites.get_mut(j).context("unknown donor")?;
        let t = (hours.get(i).context("hour")? - START) as usize;
        ensure!(
            id == s.id && (gap || !s.target) && (s.start..s.end).contains(&t) && s.obs[t].is_none(),
            "invalid training key"
        );
        let v = speed.get(i).context("speed")?;
        let d = angle.get(i).context("direction")?;
        ensure!((0.0..150.).contains(&v) && (0.0..=360.).contains(&d) && (v == 0. || d > 0.));
        s.obs[t] = Some(Wind::measured(v, d));
    }
    for s in &sites {
        ensure!(s.obs.iter().any(Option::is_some) == (gap || !s.target))
    }
    Ok(sites)
}

struct Neighbor {
    ix: usize,
    point: Point,
    dist: f64,
    weight: f64,
}
type Triangle = [(usize, f64); 3];
fn triangle(points: &[Point]) -> Option<Triangle> {
    for tri in triangulate(points).triangles.chunks_exact(3) {
        let cross = |i: usize, j: usize| points[i].x * points[j].y - points[j].x * points[i].y;
        let [a, b, c] = [tri[0], tri[1], tri[2]];
        let v = [cross(b, c), cross(c, a), cross(a, b)];
        let sum = v.iter().sum::<f64>();
        if sum.abs() > 1e-10 && v.iter().all(|x| x / sum >= 0.) {
            return Some([(a, v[0] / sum), (b, v[1] / sum), (c, v[2] / sum)]);
        }
    }
    None
}
fn neighbors(target: &Site, sites: &[Site], gap: bool) -> (Vec<Neighbor>, Option<Triangle>) {
    let mut list = Vec::new();
    let lat = target.lat.to_radians();
    for (ix, s) in sites.iter().enumerate() {
        if s.id == target.id || (!gap && s.target) {
            continue;
        }
        let phi = s.lat.to_radians();
        let dl = (s.lon - target.lon).to_radians();
        let a = ((phi - lat) / 2.).sin().powi(2) + phi.cos() * lat.cos() * (dl / 2.).sin().powi(2);
        let dist = 12742. * a.sqrt().asin();
        if !(1.0..450.).contains(&dist) {
            continue;
        }
        let az =
            (dl.sin() * phi.cos()).atan2(lat.cos() * phi.sin() - lat.sin() * phi.cos() * dl.cos());
        let point = Point {
            x: dist * az.sin(),
            y: dist * az.cos(),
        };
        list.push(Neighbor {
            ix,
            point,
            dist,
            weight: (-dist / 120.).exp() * (1. - dist / 450.).powi(2),
        })
    }
    list.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    let points: Vec<_> = list.iter().map(|n| n.point.clone()).collect();
    let tri = if points.len() >= 3 {
        triangle(&points)
    } else {
        None
    };
    (list, tri)
}
fn w1(
    sites: &[Site],
    list: &[Neighbor],
    tri: Option<Triangle>,
    t: usize,
    grid: Wind,
) -> (Wind, i32) {
    if let Some(vertices) = tri {
        let mut total = Wind::default();
        let mut full = true;
        for (i, w) in vertices {
            if let Some(obs) = sites[list[i].ix].obs[t] {
                total = total.plus(w, obs)
            } else {
                full = false;
                break;
            }
        }
        if full {
            return (total, 3);
        }
    }
    let (mut sum, mut n, mut total) = (0., 0, Wind::default());
    for nb in list {
        if let Some(obs) = sites[nb.ix].obs[t] {
            let w = 1. / nb.dist.powi(2);
            sum += w;
            total = total.plus(w, obs);
            n += 1;
            if n == 3 {
                break;
            }
        }
    }
    if n == 0 {
        (grid, 0)
    } else {
        (total.scale(1. / sum), -n)
    }
}
fn residual(
    sites: &[Site],
    list: &[Neighbor],
    background: &[&[Wind]],
    i: usize,
    t: usize,
) -> (Wind, i32) {
    let (mut sum, mut n, mut delta) = (1., 0, Wind::default());
    for nb in list {
        if let Some(obs) = sites[nb.ix].obs[t] {
            sum += nb.weight;
            n += 1;
            delta = delta.plus(nb.weight, obs.plus(-1., background[nb.ix][t]));
        }
    }
    let mut y = background[i][t].plus(1. / sum, delta);
    y.s = y.s.max(0.);
    (y, n)
}
fn temporal(s: &Site) -> Vec<Wind> {
    let mut out = s.grid.clone();
    let mut prev: Option<usize> = None;
    for (t, &v) in s.obs.iter().enumerate() {
        if let Some(w) = v {
            if let Some(p) = prev {
                for (j, x) in out[p + 1..t].iter_mut().enumerate() {
                    let f = (j + 1) as f64 / (t - p) as f64;
                    *x = s.obs[p].unwrap().scale(1. - f).plus(f, w)
                }
            }
            prev = Some(t);
        }
    }
    out
}
fn add(df: &mut DataFrame, name: &str, v: &[Wind]) -> Result<()> {
    let col = |suffix: &str| format!("{name}_{suffix}").into();
    df.with_column(Series::new(col("s"), v.iter().map(|x| x.s).collect::<Vec<_>>()).into())?;
    df.with_column(
        Series::new(
            col("d"),
            v.iter().map(|x| x.direction()).collect::<Vec<_>>(),
        )
        .into(),
    )?;
    df.with_column(
        Series::new(
            col("r"),
            v.iter().map(|x| x.u.hypot(x.v)).collect::<Vec<_>>(),
        )
        .into(),
    )?;
    Ok(())
}
fn predict(sites: &[Site], adj: &[Vec<Wind>], i: usize, out: &Path, gap: bool) -> Result<[f64; 3]> {
    let s = &sites[i];
    let times = s.start..s.end;
    let mut df = df!("hr"=>times.clone().map(|t|START+t as i32).collect::<Vec<_>>())?;
    add(&mut df, "W0", &s.grid[times.clone()])?;
    add(&mut df, "DEM", &adj[i][times.clone()])?;
    if gap {
        add(&mut df, "TIME", &temporal(s)[times.clone()])?
    }
    let start = Instant::now();
    let (list, tri) = neighbors(s, sites, gap);
    let (v, mode): (Vec<_>, Vec<_>) = times
        .clone()
        .map(|t| w1(sites, &list, tri, t, s.grid[t]))
        .unzip();
    let mut costs = [start.elapsed().as_secs_f64(), 0., 0.];
    add(&mut df, "W1", &v)?;
    df.with_column(Series::new("mode".into(), mode).into())?;
    for (k, name) in ["W2", "W3"].iter().enumerate() {
        let bg = sites
            .iter()
            .enumerate()
            .map(|(j, x)| {
                if k == 0 {
                    x.grid.as_slice()
                } else {
                    adj[j].as_slice()
                }
            })
            .collect::<Vec<_>>();
        let start = Instant::now();
        let (v, n): (Vec<_>, Vec<_>) = times
            .clone()
            .map(|t| residual(sites, &list, &bg, i, t))
            .unzip();
        costs[k + 1] = start.elapsed().as_secs_f64();
        add(&mut df, name, &v)?;
        if k == 0 {
            df.with_column(Series::new("donors".into(), n).into())?;
        }
    }
    write(&out.join(format!("{}.parquet", s.id)), df)?;
    Ok(costs)
}
pub fn run(dir: &Path, out: &Path, scope: &str) -> Result<()> {
    if matches!(scope, "hybrid" | "hybrid-guard") {
        return hybrid::run(dir, out, scope == "hybrid-guard");
    }
    let gap = scope == "G";
    ensure!(gap || scope.starts_with(['S', 'B']));
    let wall = Instant::now();
    let sites = load(dir, gap)?;
    let load_s = wall.elapsed().as_secs_f64();
    let start = Instant::now();
    let beta = fit(&sites);
    let adj = sites
        .par_iter()
        .map(|s| s.grid.iter().map(|&x| s.adjust(x, beta)).collect())
        .collect::<Vec<Vec<_>>>();
    let terrain_s = start.elapsed().as_secs_f64();
    let stage = out.with_extension("building");
    fs::create_dir(&stage)?;
    let costs = (0..sites.len())
        .into_par_iter()
        .filter(|&i| sites[i].target)
        .map(|i| predict(&sites, &adj, i, &stage, gap))
        .collect::<Result<Vec<_>>>()?;
    ensure!(!costs.is_empty());
    fs::rename(stage, out)?;
    let totals = costs
        .iter()
        .fold([0.; 3], |a, b| std::array::from_fn(|j| a[j] + b[j]));
    println!(
        "{scope},{},{},{},{load_s},{terrain_s},{},{},{},{}",
        costs.len(),
        beta[0],
        beta[1],
        totals[0],
        totals[1],
        totals[2],
        wall.elapsed().as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn site(id: &str, lon: f64) -> Site {
        Site {
            id: id.into(),
            lat: 45.,
            lon,
            start: 0,
            end: 3,
            target: false,
            tpi: 0.,
            sx: [0.; 72],
            grid: vec![Wind::from_uv(0., -5.); 3],
            obs: vec![None; 3],
        }
    }
    #[test]
    fn north_wrap_and_opposition() {
        let a = Wind::measured(4., 359.);
        let b = Wind::measured(4., 1.);
        let m = a.plus(1., b).scale(0.5);
        assert!(m.v < -3.99 && m.u.abs() < 1e-12);
        let d = m.direction().unwrap();
        assert!(d.min(360. - d) < 1e-10);
        let m = Wind::measured(4., 90.)
            .plus(1., Wind::measured(4., 270.))
            .scale(0.5);
        assert_eq!(m.s, 4.);
        assert!(m.direction().is_none());
        assert!(Wind::default().direction().is_none());
    }
    #[test]
    fn terrain_wrap_flat_and_weak_flow() {
        let mut s = site("A", 0.);
        let w = s.grid[0];
        assert_eq!(s.adjust(w, [3., 5.]).s, w.s);
        s.sx[71] = 10.;
        assert_eq!(shelter(&s.sx, 357.5), 5.);
        assert_eq!(shelter(&s.sx, -2.5), 5.);
        s.tpi = 100.;
        assert!((s.adjust(w, [20., 0.]).s - 7.).abs() < 1e-10);
        assert_eq!(s.adjust(Wind::default(), [2., 3.]).s, 0.);
    }
    #[test]
    fn triangle_inside_and_outside() {
        let pts = [
            Point { x: -1., y: -1. },
            Point { x: 1., y: -1. },
            Point { x: 0., y: 1. },
        ];
        let tri = triangle(&pts).unwrap();
        for (i, w) in tri {
            assert_eq!(w, if i == 2 { 0.5 } else { 0.25 })
        }
        assert!(
            triangle(&pts.map(|p| Point {
                x: p.x + 3.,
                y: p.y
            }))
            .is_none()
        );
    }
    #[test]
    fn donor_exclusion_and_shrinkage() {
        let mut sites = [site("A", 0.), site("B", 0.4), site("C", 0.5)];
        sites[0].target = true;
        sites[2].target = true;
        sites[1].obs[1] = Some(Wind::measured(3., 360.));
        let (n, t) = neighbors(&sites[0], &sites, false);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].ix, 1);
        let grid = sites.iter().map(|s| s.grid.as_slice()).collect::<Vec<_>>();
        let (pred, count) = residual(&sites, &n, &grid, 0, 1);
        assert_eq!(count, 1);
        assert!((3.0..5.0).contains(&pred.s));
        assert_eq!(residual(&sites, &n, &grid, 0, 0).0.s, 5.);
        assert_eq!(w1(&sites, &n, t, 0, grid[0][0]).1, 0);
        assert_eq!(w1(&sites, &n, t, 1, grid[0][1]).1, -1);
    }
    #[test]
    fn time_uses_only_brackets() {
        let mut s = site("A", 0.);
        s.obs[0] = Some(Wind::measured(1., 90.));
        assert_eq!(temporal(&s)[1].s, 5.);
        s.obs[2] = Some(Wind::measured(3., 90.));
        assert_eq!(temporal(&s)[1].s, 2.);
    }
}
