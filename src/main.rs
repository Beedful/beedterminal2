mod commands;
mod traits;

use crate::traits::Command;
use std::io::Write;
use std::time::Instant;
// use std::fs;
// use crate::commands::system::*;
// use crate::commands::utility::*;

fn main() {
    // 1. Collect all commands in a single Vec
    let mut commands: Vec<Box<dyn Command>> = vec![];
    // Add system commands
    let system_indices = {
        let start = commands.len();
        let new_cmds = commands::system::commands();
        let indices: Vec<usize> = (start..start + new_cmds.len()).collect();
        commands.extend(new_cmds);
        indices
    };
    // Add utility commands
    let utility_indices = {
        let start = commands.len();
        let new_cmds = commands::utility::commands();
        let indices: Vec<usize> = (start..start + new_cmds.len()).collect();
        commands.extend(new_cmds);
        indices
    };
    // Add beed group commands
    let beed_start = commands.len();
    commands.push(Box::new(commands::beed::InfoCommand));
    let beed_indices = vec![beed_start];
    // Add term group commands
    let term_start = commands.len();
    commands.push(Box::new(commands::term::ListCommand));
    let term_indices = vec![term_start];

    // 2. Create command groups using indices
    let command_groups = vec![
        traits::CommandGroup::new("beed", beed_indices),
        traits::CommandGroup::new("term", term_indices),
        traits::CommandGroup::new("system", system_indices),
        traits::CommandGroup::new("utility", utility_indices),
    ];

    println!("Welcome to BeedTerminal 2");
    println!("Type 'exit' to exit");
    let mut input: String = String::new(); // input string

    while input.trim() != "exit" {
        input.clear();
        let cwd: std::path::PathBuf = std::env::current_dir().unwrap(); // get cwd to print
        print!("{} $ ", cwd.display()); // print command prompt
        std::io::stdout().flush().unwrap(); // flush stdout
        std::io::stdin().read_line(&mut input).unwrap(); // read input
        let args: Vec<&str> = input.trim().split_whitespace().collect(); // take arguments

        let cmd_name = args.get(0).unwrap_or(&"");

        // take exit command
        if input.trim() == "exit" {
            break;
        }

        // Try group/subcommand first
        if let Some(group) = command_groups
            .iter()
            .find(|group| group.name() == *cmd_name)
        {
            if args.len() > 1 {
                let sub_command = args[1];
                for &idx in &group.command_indices {
                    let command = &commands[idx];
                    if command.name() == sub_command {
                        let time_start = Instant::now();
                        let output = command.execute(&args[2..].join(" "));
                        if output == "" {
                            println!("{:.2?}", time_start.elapsed().as_micros());
                            print!("");
                            break;
                        }
                        println!("{}", output);
                        let time_end = time_start.elapsed().as_micros();
                        println!("{:.2?}", time_end);
                        break;
                    }
                }
            } else {
                println!("Please specify a sub-command");
            }
            continue;
        }

        // Try flat command list
        let mut found = false;
        for cmd in &commands {
            if cmd.name() == *cmd_name {
                let time_start = Instant::now();
                let output = cmd.execute(&args[1..].join(" "));
                if output == "" {
                    println!("{:.2}", time_start.elapsed().as_micros());
                    print!("");
                    found = true;
                    break;
                }
                println!("{}", output);
                let time_end = time_start.elapsed().as_micros();
                println!("{:.2?}", time_end);
                found = true;
                break;
            }
        }
        if !found && !cmd_name.is_empty() {
            println!("Unknown command: {}", cmd_name);
        }
    }

    println!("Bye!");
}
