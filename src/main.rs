// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-asp <command>");
        eprintln!(
            "commands: add remove activate deactivate enqueue dequeue list list-repo save load"
        );
        return Ok(());
    }

    let mut state = sigmaos_asp::AspState::new();

    match args[0].as_str() {
        "add" => {
            if args.len() != 5 {
                return Err("usage: sigmaos-asp add <package> <repo> <version> <url>".into());
            }
            let repo: sigmaos_asp::Repo = args[2].parse()?;
            let entry = sigmaos_asp::BuildEntry::new(&args[1], repo, &args[3], &args[4])?;
            state.add_build(entry)?;
            println!("build entry '{}' added", args[1]);
        }
        "remove" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-asp remove <package>".into());
            }
            state.remove_build(&args[1])?;
            println!("build entry '{}' removed", args[1]);
        }
        "activate" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-asp activate <package>".into());
            }
            state.set_active(&args[1])?;
            println!("build entry '{}' activated", args[1]);
        }
        "deactivate" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-asp deactivate <package>".into());
            }
            state.clear_active(&args[1]);
            println!("build entry '{}' deactivated", args[1]);
        }
        "enqueue" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-asp enqueue <package>".into());
            }
            state.enqueue(&args[1]);
            println!("package '{}' enqueued", args[1]);
        }
        "dequeue" => {
            if let Some(pkg) = state.dequeue() {
                println!("dequeued: {}", pkg);
            } else {
                println!("queue is empty");
            }
        }
        "list" => {
            for entry in state.list_builds() {
                println!(
                    "{}: {} ({})",
                    entry.package,
                    entry.repo.as_str(),
                    entry.version
                );
            }
        }
        "list-repo" => {
            if args.len() != 2 {
                return Err("usage: sigmaos-asp list-repo <repo>".into());
            }
            let repo: sigmaos_asp::Repo = args[1].parse()?;
            for entry in state.list_by_repo(repo) {
                println!("{}: {}", entry.package, entry.version);
            }
        }
        "save" => {
            let path = sigmaos_asp::AspState::state_path();
            state.save_to(&path)?;
            println!("state saved to {}", path.display());
        }
        "load" => {
            let path = sigmaos_asp::AspState::state_path();
            state = sigmaos_asp::AspState::load_from(&path)?;
            println!(
                "state loaded from {} ({} builds, {} active, {} queued)",
                path.display(),
                state.builds.len(),
                state.active_builds.len(),
                state.queue.len()
            );
        }
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }

    Ok(())
}
