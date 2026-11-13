// SPDX-License-Identifier: GPL-3.0-or-later
use clap::Parser;
use tahoe_glass::cli::{self, Cli};
use tahoe_glass::core::{apply, preset::PresetDirs, store::DconfStore};

fn main() {
    let args = Cli::parse();
    let Some(command) = args.command else {
        std::process::exit(tahoe_glass::ui::run().into());
    };
    let code = cli::run(
        command,
        &DconfStore,
        &PresetDirs::system(),
        &apply::default_state_file(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    std::process::exit(code);
}
