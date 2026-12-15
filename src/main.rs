//! arch-install-scripts — guided install planner CLI.

use sigmaos_arch_install_scripts::{mirrorlist, plan_install, InstallConfig};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("plan") => {
            let cfg = InstallConfig::default();
            match plan_install(&cfg) {
                Ok(p) => println!("{}\nsteps: {:?}", p.summary, p.steps),
                Err(e) => {
                    eprintln!("install: {e}");
                    std::process::exit(1);
                }
            }
        }
        Some("mirror") => {
            let region = args.get(1).map(|s| s.as_str()).unwrap_or("US");
            print!("{}", mirrorlist(region));
        }
        _ => eprintln!("usage: arch-install-scripts <plan|mirror [region]>"),
    }
}
