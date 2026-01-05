use anyhow::{Result, anyhow};
use chrono::NaiveDate;
use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::{Read};
use std::path::{Path, PathBuf};

/// --------------------
/// DATA MODELS
/// --------------------

#[derive(Debug, Serialize, Deserialize, Clone, ValueEnum)]
enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Task {
    id: usize,
    description: String,
    done: bool,
    priority: Priority,
    tags: Vec<String>,
    project: Option<String>,
    due: Option<NaiveDate>,
}

/// --------------------
/// CLI
/// --------------------

#[derive(Parser, Debug)]
#[command(name = "task", version, about = "Vulti Rust CLI Manager")]
struct Args {
    #[command(subcommand)]
    cmd: Command,

    /// Custom task file path
    #[arg(long, default_value = "tasks.json")]
    file: PathBuf,
}

#[derive(Subcommand, Debug)]
enum Command {
    Add {
        task: String,

        #[arg(long, default_value = "medium")]
        priority: Priority,

        #[arg(long)]
        tag: Vec<String>,

        #[arg(long)]
        project: Option<String>,

        #[arg(long)]
        due: Option<NaiveDate>,
    },

    Edit {
        index: usize,
        description: String,
    },

    Done {
        index: usize,
    },

    Delete {
        index: usize,
    },

    Rm {
        index: usize,
    },

    List {
        #[arg(long)]
        done: bool,

        #[arg(long)]
        pending: bool,

        #[arg(long)]
        project: Option<String>,

        #[arg(long)]
        tag: Option<String>,
    },

    Clear,
}

/// --------------------
/// FILE HANDLING
/// --------------------
fn load_tasks(path: &Path) -> Result<Vec<Task>> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)?;

    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    if contents.trim().is_empty() {
        Ok(Vec::new())
    } else {
        Ok(serde_json::from_str(&contents)?)
    }
}

fn save_tasks(path: &Path, tasks: &[Task]) -> Result<()> {
    let json = serde_json::to_string_pretty(tasks)?;
    std::fs::write(path, json)?;
    Ok(())
}

/// --------------------
/// HELPERS
/// --------------------
fn next_id(tasks: &[Task]) -> usize {
    tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

fn find_task_mut(tasks: &mut [Task], id: usize) -> Result<&mut Task> {
    tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or_else(|| anyhow!("Task with index {} not found", id))
}

fn sort_tasks(tasks: &mut [Task]) {
    tasks.sort_by_key(|t| (t.done, t.priority.clone() as u8));
}

/// --------------------
/// MAIN
/// --------------------
fn main() -> Result<()> {
    let args = Args::parse();
    let mut tasks = load_tasks(&args.file)?;

    match args.cmd {
        Command::Add {
            task,
            priority,
            tag,
            project,
            due,
        } => {
            tasks.push(Task {
                id: next_id(&tasks),
                description: task,
                done: false,
                priority,
                tags: tag,
                project,
                due,
            });
            sort_tasks(&mut tasks);
            save_tasks(&args.file, &tasks)?;
        }

        Command::Edit { index, description } => {
            let task = find_task_mut(&mut tasks, index)?;
            task.description = description;
            save_tasks(&args.file, &tasks)?;
        }

        Command::Done { index } => {
            let task = find_task_mut(&mut tasks, index)?;
            task.done = true;
            sort_tasks(&mut tasks);
            save_tasks(&args.file, &tasks)?;
        }

        Command::Delete { index } | Command::Rm { index } => {
            let len_before = tasks.len();
            tasks.retain(|t| t.id != index);

            if tasks.len() == len_before {
                return Err(anyhow!("Task with index {} not found", index));
            }

            save_tasks(&args.file, &tasks)?;
        }

        Command::List {
            done,
            pending,
            project,
            tag,
        } => {
            if done && pending {
                return Err(anyhow!("Cannot use --done and --pending together"));
            }

            for task in tasks.iter().filter(|t| {
                (!done || t.done)
                    && (!pending || !t.done)
                    && project
                        .as_ref()
                        .map_or(true, |p| t.project.as_deref() == Some(p))
                    && tag
                        .as_ref()
                        .map_or(true, |tg| t.tags.iter().any(|x| x == tg))
            }) {
                println!(
                    "[{}] {}. {} | {:?} | tags: {:?}{}{}",
                    if task.done { "x" } else { " " },
                    task.id,
                    task.description,
                    task.priority,
                    task.tags,
                    task.project
                        .as_ref()
                        .map(|p| format!(" | project: {}", p))
                        .unwrap_or_default(),
                    task.due
                        .map(|d| format!(" | due: {}", d))
                        .unwrap_or_default()
                );
            }
        }

        Command::Clear => {
            tasks.clear();
            save_tasks(&args.file, &tasks)?;
        }
    }

    Ok(())
}
