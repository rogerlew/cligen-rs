//! Build or validate one immutable, source-only weather product.
use anyhow::{Result, bail};
use ghcn_hourly::weather::Product;
use std::{
    io::{self, Read},
    path::Path,
};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [action, root, product] = args.as_slice() else {
        bail!("build|verify|index INPUTS PRODUCT")
    };
    let product = Product::parse(product)?;
    let root = Path::new(root);
    match action.as_str() {
        "verify" => {
            product.load(root)?;
        }
        "build" | "index" => {
            let mut bytes = Vec::new();
            io::stdin().read_to_end(&mut bytes)?;
            if action == "index" {
                print!("{}", product.index(&bytes)?);
            } else {
                product.build(root, &bytes)?;
            }
        }
        _ => bail!("unknown weather action"),
    }
    Ok(())
}
