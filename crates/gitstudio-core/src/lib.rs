//! GitStudio core: everything the UI calls goes through [`dispatch`], so the Tauri shell and the
//! dev HTTP bridge share one command surface.

pub mod crash_log;
pub mod credentials;
pub mod error;
pub mod git;
pub mod github;
pub mod gitkraken;
pub mod gitlab;
pub mod history;
pub mod launch;
pub mod launchpad;
pub mod overlay;
pub mod overlay_install;
pub mod page_cache;
pub mod settings;
pub mod shell_menu;
pub mod ssh;
pub mod support;
pub mod terminal;
pub mod text;
pub mod token;
pub mod workspace;

use std::path::PathBuf;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub use error::{Error, Result};
use git::Repo;

fn arg<T: DeserializeOwned>(args: &Value, key: &str) -> Result<T> {
    let v = args.get(key).cloned().unwrap_or(Value::Null);
    serde_json::from_value(v).map_err(|e| Error::Invalid(format!("argument `{key}`: {e}")))
}

fn opt<T: DeserializeOwned>(args: &Value, key: &str) -> Result<Option<T>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => serde_json::from_value(v.clone())
            .map(Some)
            .map_err(|e| Error::Invalid(format!("argument `{key}`: {e}"))),
    }
}

async fn repo(args: &Value) -> Result<Repo> {
    let path: String = arg(args, "repo")?;
    Repo::open(&PathBuf::from(path)).await
}

/// Stored GitHub token, if any. Network git commands use it for github.com remotes.
fn token() -> Option<String> {
    github::load_token().ok().flatten()
}

fn done() -> Result<Value> {
    Ok(Value::Null)
}

/// Run one UI command. `args` is a JSON object; the result is JSON.
pub async fn dispatch(cmd: &str, args: Value) -> Result<Value> {
    let a = &args;
    Ok(match cmd {
        // ---- app ----
        "app.gitVersion" => json!(git::version().await?),
        "app.ensureGitDefaults" => json!(git::ensure_git_defaults().await?),
        // ---- SSH ----
        "ssh.info" => serde_json::to_value(ssh::info().await?)?,
        "ssh.save" => {
            let s: ssh::SshSettings = arg(a, "ssh")?;
            let mut all = settings::load();
            all.ssh = s;
            settings::save(&all)?;
            serde_json::to_value(ssh::info().await?)?
        }
        "ssh.generate" => {
            let comment: Option<String> = opt(a, "comment")?;
            let pass: Option<String> = opt(a, "passphrase")?;
            serde_json::to_value(
                ssh::generate(
                    &arg::<String>(a, "name")?,
                    comment.as_deref().unwrap_or(""),
                    pass.as_deref().unwrap_or(""),
                )
                .await?,
            )?
        }
        "ssh.test" => {
            let host: Option<String> = opt(a, "host")?;
            serde_json::to_value(ssh::test(host.as_deref().unwrap_or("github.com")).await?)?
        }

        // ---- workspaces ----
        "workspace.list" => serde_json::to_value(workspace::load())?,
        "workspace.save" => {
            let w: workspace::Workspaces = arg(a, "workspaces")?;
            workspace::save(&w)?;
            serde_json::to_value(workspace::load())?
        }
        "workspace.scan" => {
            let root: String = arg(a, "root")?;
            let depth: Option<u32> = opt(a, "depth")?;
            let root = PathBuf::from(root);
            let depth = depth.unwrap_or(3).min(6);
            json!(
                tokio::task::spawn_blocking(move || workspace::scan(&root, depth))
                    .await
                    .map_err(|e| Error::Invalid(e.to_string()))?
            )
        }
        "workspace.status" => {
            let repos: Vec<String> = arg(a, "repos")?;
            serde_json::to_value(workspace::status(repos).await)?
        }
        "app.openTerminal" => {
            git::open_terminal(
                &PathBuf::from(arg::<String>(a, "path")?),
                &settings::load().terminal,
            )?;
            return done();
        }
        "settings.get" => serde_json::to_value(settings::load())?,
        // Activity Logs file and UI state file (see history.rs).
        "history.load" => serde_json::to_value(history::load()?)?,
        "history.append" => {
            let entries: Vec<Value> = arg(a, "entries")?;
            serde_json::to_value(history::append(&entries)?)?
        }
        "history.clear" => {
            let repo: Option<String> = opt(a, "repo")?;
            serde_json::to_value(history::clear(repo.as_deref())?)?
        }
        // File-manager status icons (overlay.rs, overlay_install.rs).
        "overlay.info" => {
            let dir: Option<String> = opt(a, "resourceDir")?;
            serde_json::to_value(overlay_install::info(
                dir.as_deref().map(std::path::Path::new),
            ))?
        }
        "overlay.enable" => {
            let dir: Option<String> = opt(a, "resourceDir")?;
            let d = dir.clone();
            serde_json::to_value(
                tokio::task::spawn_blocking(move || {
                    overlay_install::enable(d.as_deref().map(std::path::Path::new))
                })
                .await
                .map_err(|e| Error::Invalid(e.to_string()))??,
            )?
        }
        "overlay.disable" => {
            let dir: Option<String> = opt(a, "resourceDir")?;
            serde_json::to_value(
                tokio::task::spawn_blocking(move || {
                    overlay_install::disable(dir.as_deref().map(std::path::Path::new))
                })
                .await
                .map_err(|e| Error::Invalid(e.to_string()))??,
            )?
        }
        "overlay.refresh" => {
            let n = tokio::task::spawn_blocking(overlay::refresh)
                .await
                .map_err(|e| Error::Invalid(e.to_string()))??;
            json!({ "repos": n })
        }
        "overlay.restartFileManager" => {
            overlay_install::restart_file_manager()?;
            return done();
        }
        // Context menu action ("Open with GitStudio").
        "app.takeLaunchActions" => serde_json::to_value(launch::take())?,
        "shellMenu.info" => json!({ "installed": shell_menu::installed() }),
        "shellMenu.set" => {
            let on: bool = arg(a, "enabled")?;
            let mut s = settings::load();
            s.context_menu = on;
            settings::save(&s)?;
            tokio::task::spawn_blocking(move || {
                if on {
                    shell_menu::install()
                } else {
                    shell_menu::remove()
                }
            })
            .await
            .map_err(|e| Error::Invalid(e.to_string()))??;
            json!({ "installed": shell_menu::installed() })
        }
        "app.logCrash" => {
            crash_log::append(&arg::<String>(a, "source")?, &arg::<String>(a, "detail")?)?;
            return done();
        }
        "state.load" => Value::Object(history::state_load()),
        "state.set" => {
            history::state_set(arg(a, "changes")?)?;
            return done();
        }
        "settings.set" => {
            let s: settings::Settings = arg(a, "settings")?;
            serde_json::to_value(settings::save_preferences(s)?)?
        }
        // Global config, or the given repository's own (local) config when `repo` is set.
        "gitconfig.get" => {
            let keys: Vec<String> = arg(a, "keys")?;
            let r = match opt::<String>(a, "repo")? {
                Some(p) => Some(Repo::open(&PathBuf::from(p)).await?),
                None => None,
            };
            let mut out = serde_json::Map::new();
            for k in keys {
                let v = git::config_get(r.as_ref(), &k).await?;
                out.insert(k, json!(v));
            }
            Value::Object(out)
        }
        "gitconfig.set" => {
            let value: Option<String> = opt(a, "value")?;
            let r = match opt::<String>(a, "repo")? {
                Some(p) => Some(Repo::open(&PathBuf::from(p)).await?),
                None => None,
            };
            git::config_set(r.as_ref(), &arg::<String>(a, "key")?, value.as_deref()).await?;
            return done();
        }
        "credentials.list" => {
            let r = match opt::<String>(a, "repo")? {
                Some(p) => Some(Repo::open(&PathBuf::from(p)).await?),
                None => None,
            };
            serde_json::to_value(credentials::hosts(r.as_ref()).await?)?
        }
        "credentials.save" => {
            credentials::save(
                &arg::<String>(a, "host")?,
                &arg::<String>(a, "username")?,
                &arg::<String>(a, "password")?,
            )
            .await?;
            return done();
        }
        "credentials.erase" => {
            let username: Option<String> = opt(a, "username")?;
            credentials::erase(&arg::<String>(a, "host")?, username.as_deref()).await?;
            return done();
        }
        "credentials.choose" => {
            let r = match opt::<String>(a, "repo")? {
                Some(p) => Some(Repo::open(&PathBuf::from(p)).await?),
                None => None,
            };
            let username: Option<String> = opt(a, "username")?;
            credentials::choose(r.as_ref(), &arg::<String>(a, "host")?, username.as_deref())
                .await?;
            return done();
        }
        "gitkraken.detect" => match gitkraken::read() {
            None => Value::Null,
            Some(d) => json!({
                "repos": d.repos.len(),
                "tabs": d.tabs.len(),
                "ssh": d.ssh_private_key.is_some(),
            }),
        },
        "gitkraken.import" => {
            let ssh: Option<bool> = opt(a, "ssh")?;
            serde_json::to_value(gitkraken::import(ssh.unwrap_or(true))?)?
        }
        "app.openEditor" => {
            git::open_in_editor(
                &settings::load().external_editor,
                &PathBuf::from(arg::<String>(a, "path")?),
            )?;
            return done();
        }
        "settings.forgetRecent" => {
            serde_json::to_value(settings::forget_recent(&arg::<String>(a, "path")?)?)?
        }

        // ---- repository ----
        "repo.open" => {
            let r = repo(a).await?;
            // Large histories page slowly without git's commit-graph: write it in the background.
            git::commit_graph::ensure(&r.root, &r.git_dir);
            // Thousands of loose ref files slow every ref listing: pack them, like `git gc`.
            git::commit_graph::pack_refs_if_many(&r.root, &r.git_dir);
            // `quick`: branch and HEAD from files, no `git status` (the UI reads it next).
            let quick: Option<bool> = opt(a, "quick")?;
            let info = if quick == Some(true) {
                r.info_quick().await?
            } else {
                r.info().await?
            };
            settings::touch_recent(&info.path, &info.name)?;
            serde_json::to_value(info)?
        }
        "repo.init" => {
            let path: String = arg(a, "path")?;
            let branch: Option<String> = opt(a, "branch")?;
            let default_branch = settings::load().default_branch;
            let r = git::init(
                &PathBuf::from(path),
                branch
                    .as_deref()
                    .filter(|b| !b.is_empty())
                    .unwrap_or(&default_branch),
            )
            .await?;
            let info = r.info().await?;
            settings::touch_recent(&info.path, &info.name)?;
            serde_json::to_value(info)?
        }
        "repo.clone" => {
            let url: String = arg(a, "url")?;
            let dest: String = arg(a, "dest")?;
            let opts: Option<git::CloneOptions> = opt(a, "options")?;
            let r = git::clone_with(
                &url,
                &PathBuf::from(dest),
                token().as_deref(),
                opts.unwrap_or_default(),
            )
            .await?;
            let info = r.info().await?;
            settings::touch_recent(&info.path, &info.name)?;
            serde_json::to_value(info)?
        }
        "repo.info" => serde_json::to_value(repo(a).await?.info().await?)?,
        "repo.stamp" => serde_json::to_value(repo(a).await?.stamp())?,
        "repo.log" => {
            let limit: Option<u32> = opt(a, "limit")?;
            let skip: Option<u32> = opt(a, "skip")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .log_view(
                        limit.unwrap_or(1000).min(20_000),
                        skip.unwrap_or(0),
                        &opt::<git::LogView>(a, "view")?.unwrap_or_default(),
                    )
                    .await?,
            )?
        }
        "repo.refs" => serde_json::to_value(repo(a).await?.refs().await?)?,
        // The first screen kept on disk, shown at once while git catches up.
        "page.load" => page_cache::load(&arg::<String>(a, "repo")?),
        "page.save" => {
            page_cache::save(&arg::<String>(a, "repo")?, arg::<Value>(a, "page")?)?;
            return done();
        }
        "repo.load" => {
            let limit: Option<u32> = opt(a, "limit")?;
            let skip: Option<u32> = opt(a, "skip")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .load(
                        limit.unwrap_or(1000).min(20_000),
                        skip.unwrap_or(0),
                        &opt::<git::LogView>(a, "view")?.unwrap_or_default(),
                    )
                    .await?,
            )?
        }
        "repo.reflog" => {
            let limit: Option<u32> = opt(a, "limit")?;
            let skip: Option<u32> = opt(a, "skip")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .reflog(limit.unwrap_or(100).min(1000), skip.unwrap_or(0))
                    .await?,
            )?
        }
        "repo.commit" => serde_json::to_value(
            repo(a)
                .await?
                .commit_detail(&arg::<String>(a, "hash")?)
                .await?,
        )?,
        "repo.diff" => {
            let req: git::DiffRequest = arg(a, "request")?;
            json!(repo(a).await?.diff(&req).await?)
        }
        // ---- files, blame, history ----
        "file.read" => {
            let rev: Option<String> = opt(a, "rev")?;
            let enc: Option<String> = opt(a, "encoding")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .read_file(&arg::<String>(a, "path")?, rev.as_deref(), enc.as_deref())
                    .await?,
            )?
        }
        "merge.preview" => {
            let ours: Option<String> = opt(a, "ours")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .merge_preview(&arg::<String>(a, "theirs")?, ours.as_deref())
                    .await?,
            )?
        }
        "merge.previewFile" => {
            let o = |k: &str| opt::<String>(a, k);
            let (base, ours, theirs) = (o("base")?, o("ours")?, o("theirs")?);
            serde_json::to_value(
                repo(a)
                    .await?
                    .merge_preview_file(
                        base.as_deref(),
                        ours.as_deref(),
                        theirs.as_deref(),
                        &arg::<String>(a, "oursLabel")?,
                        &arg::<String>(a, "theirsLabel")?,
                    )
                    .await?,
            )?
        }
        "conflict.versions" => serde_json::to_value(
            repo(a)
                .await?
                .conflict_versions(&arg::<String>(a, "path")?)
                .await?,
        )?,
        "file.write" => {
            let format: text::TextFormat = arg(a, "format")?;
            repo(a).await?.write_file(
                &arg::<String>(a, "path")?,
                &arg::<String>(a, "content")?,
                &format,
            )?;
            return done();
        }
        "file.encodings" => json!(text::COMMON),
        "repo.blame" => {
            let rev: Option<String> = opt(a, "rev")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .blame(&arg::<String>(a, "path")?, rev.as_deref())
                    .await?,
            )?
        }
        "repo.fileHistory" => {
            let limit: Option<u32> = opt(a, "limit")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .file_history(&arg::<String>(a, "path")?, limit.unwrap_or(500))
                    .await?,
            )?
        }
        "repo.listFiles" => {
            serde_json::to_value(repo(a).await?.list_files(&arg::<String>(a, "rev")?).await?)?
        }
        "repo.compare" => serde_json::to_value(
            repo(a)
                .await?
                .compare_with_worktree(&arg::<String>(a, "hash")?)
                .await?,
        )?,
        "repo.compareCommits" => serde_json::to_value(
            repo(a)
                .await?
                .compare_commits(&arg::<String>(a, "base")?, &arg::<String>(a, "target")?)
                .await?,
        )?,
        "history.reword" => {
            repo(a)
                .await?
                .reword(&arg::<String>(a, "hash")?, &arg::<String>(a, "message")?)
                .await?;
            return done();
        }
        "history.amendMessage" => json!(
            repo(a)
                .await?
                .amend_message(&arg::<String>(a, "hash")?, &arg::<String>(a, "message")?)
                .await?
        ),
        "history.remotesContaining" => json!(
            repo(a)
                .await?
                .remotes_containing(&arg::<String>(a, "hash")?)
                .await?
        ),
        "tools.list" => serde_json::to_value(git::extras::merge_tools().await?)?,
        "tools.set" => {
            git::extras::set_tool(&arg::<String>(a, "kind")?, &arg::<String>(a, "name")?).await?;
            return done();
        }
        "tools.merge" => {
            repo(a)
                .await?
                .run_mergetool(&arg::<String>(a, "path")?)
                .await?;
            return done();
        }
        "tools.diff" => {
            let staged: Option<bool> = opt(a, "staged")?;
            let commit: Option<String> = opt(a, "commit")?;
            repo(a)
                .await?
                .run_difftool(
                    &arg::<String>(a, "path")?,
                    staged.unwrap_or(false),
                    commit.as_deref(),
                )
                .await?;
            return done();
        }
        "maintenance.stats" => serde_json::to_value(repo(a).await?.repo_stats().await?)?,
        "maintenance.run" => serde_json::to_value(
            repo(a)
                .await?
                .maintenance(&arg::<String>(a, "task")?)
                .await?,
        )?,
        "file.blob" => {
            let rev: Option<String> = opt(a, "rev")?;
            let max: Option<u64> = opt(a, "max")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .file_blob(
                        &arg::<String>(a, "path")?,
                        rev.as_deref(),
                        max.unwrap_or(32 << 20),
                    )
                    .await?,
            )?
        }
        "bisect.state" => serde_json::to_value(repo(a).await?.bisect_state().await?)?,
        "bisect.start" => {
            let bad: Option<String> = opt(a, "bad")?;
            let good: Option<String> = opt(a, "good")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .bisect_start(bad.as_deref(), good.as_deref())
                    .await?,
            )?
        }
        "bisect.mark" => {
            let rev: Option<String> = opt(a, "rev")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .bisect_mark(&arg::<String>(a, "mark")?, rev.as_deref())
                    .await?,
            )?
        }
        "bisect.reset" => {
            repo(a).await?.bisect_reset().await?;
            return done();
        }
        "signing.commit" => serde_json::to_value(
            repo(a)
                .await?
                .commit_signature(&arg::<String>(a, "hash")?)
                .await?,
        )?,
        "signing.get" => {
            let scope: Option<String> = opt(a, "scope")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .signing_config(scope.as_deref().unwrap_or("effective"))
                    .await?,
            )?
        }
        "signing.set" => {
            let cfg: git::extras::SigningConfig = arg(a, "config")?;
            repo(a)
                .await?
                .set_signing(&cfg, &arg::<String>(a, "scope")?)
                .await?;
            return done();
        }
        "lfs.info" => serde_json::to_value(repo(a).await?.lfs_info().await?)?,
        "lfs.track" => {
            repo(a)
                .await?
                .lfs_track(&arg::<String>(a, "pattern")?)
                .await?;
            return done();
        }
        "lfs.untrack" => {
            repo(a)
                .await?
                .lfs_untrack(&arg::<String>(a, "pattern")?)
                .await?;
            return done();
        }
        "lfs.install" => {
            repo(a).await?.lfs_install().await?;
            return done();
        }
        "lfs.op" => serde_json::to_value(repo(a).await?.lfs_op(&arg::<String>(a, "op")?).await?)?,
        "submodule.list" => serde_json::to_value(repo(a).await?.submodules().await?)?,
        "submodule.update" => {
            let paths: Option<Vec<String>> = opt(a, "paths")?;
            let recursive: Option<bool> = opt(a, "recursive")?;
            repo(a)
                .await?
                .submodule_update(&paths.unwrap_or_default(), recursive.unwrap_or(true))
                .await?;
            return done();
        }
        "submodule.sync" => {
            repo(a).await?.submodule_sync().await?;
            return done();
        }
        "submodule.add" => {
            let branch: Option<String> = opt(a, "branch")?;
            repo(a)
                .await?
                .submodule_add(
                    &arg::<String>(a, "url")?,
                    &arg::<String>(a, "path")?,
                    branch.as_deref(),
                )
                .await?;
            return done();
        }
        "submodule.deinit" => {
            let force: Option<bool> = opt(a, "force")?;
            repo(a)
                .await?
                .submodule_deinit(&arg::<String>(a, "path")?, force.unwrap_or(false))
                .await?;
            return done();
        }
        "history.search" => {
            let limit: Option<u32> = opt(a, "limit")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .search_commits(
                        &arg::<git::CommitSearch>(a, "query")?,
                        limit.unwrap_or(200).min(2000),
                    )
                    .await?,
            )?
        }
        "history.rebasePlan" => serde_json::to_value(
            repo(a)
                .await?
                .rebase_plan(&arg::<String>(a, "from")?)
                .await?,
        )?,
        "history.rebaseSteps" => {
            let steps: Vec<git::files::RebaseStep> = arg(a, "steps")?;
            repo(a)
                .await?
                .rebase_steps(&arg::<String>(a, "from")?, &steps)
                .await?;
            return done();
        }
        "history.move" => {
            repo(a)
                .await?
                .move_commit(&arg::<String>(a, "hash")?, arg::<bool>(a, "down")?)
                .await?;
            return done();
        }
        "history.drop" => {
            repo(a)
                .await?
                .drop_commit(&arg::<String>(a, "hash")?)
                .await?;
            return done();
        }
        "patch.create" => {
            let dest = PathBuf::from(arg::<String>(a, "dest")?);
            let hashes: Option<Vec<String>> = opt(a, "hashes")?;
            let r = repo(a).await?;
            match hashes {
                Some(h) => r.create_patches(&h, &dest).await?,
                None => r.create_patch(&arg::<String>(a, "hash")?, &dest).await?,
            }
            return done();
        }
        "patch.apply" => {
            repo(a)
                .await?
                .apply_patch_file(&PathBuf::from(arg::<String>(a, "file")?))
                .await?;
            return done();
        }

        // ---- worktrees ----
        "worktree.list" => serde_json::to_value(repo(a).await?.worktrees().await?)?,
        "worktree.add" => {
            let req: git::files::NewWorktree = arg(a, "request")?;
            repo(a).await?.add_worktree(&req).await?;
            return done();
        }
        "worktree.remove" => {
            let force: Option<bool> = opt(a, "force")?;
            repo(a)
                .await?
                .remove_worktree(&arg::<String>(a, "path")?, force.unwrap_or(false))
                .await?;
            return done();
        }
        "worktree.lock" => {
            repo(a)
                .await?
                .lock_worktree(&arg::<String>(a, "path")?, arg(a, "lock")?)
                .await?;
            return done();
        }
        "worktree.prune" => {
            repo(a).await?.prune_worktrees().await?;
            return done();
        }

        "repo.identity" => serde_json::to_value(repo(a).await?.identity().await?)?,
        "repo.setIdentity" => {
            repo(a)
                .await?
                .set_identity(
                    &arg::<String>(a, "name")?,
                    &arg::<String>(a, "email")?,
                    arg(a, "global")?,
                )
                .await?;
            return done();
        }
        "repo.headMessage" => json!(repo(a).await?.head_message().await?),

        // ---- working tree ----
        "index.stage" => {
            repo(a)
                .await?
                .stage(&arg::<Vec<String>>(a, "paths")?)
                .await?;
            return done();
        }
        "index.unstage" => {
            repo(a)
                .await?
                .unstage(&arg::<Vec<String>>(a, "paths")?)
                .await?;
            return done();
        }
        "index.discard" => {
            let tracked: Vec<String> = opt(a, "tracked")?.unwrap_or_default();
            let untracked: Vec<String> = opt(a, "untracked")?.unwrap_or_default();
            repo(a).await?.discard(&tracked, &untracked).await?;
            return done();
        }
        "index.applyPatch" => {
            repo(a)
                .await?
                .apply_patch(
                    &arg::<String>(a, "patch")?,
                    arg(a, "cached")?,
                    arg(a, "reverse")?,
                    opt::<String>(a, "encoding")?.as_deref(),
                )
                .await?;
            return done();
        }
        "index.commit" => {
            let amend: Option<bool> = opt(a, "amend")?;
            repo(a)
                .await?
                .commit(&arg::<String>(a, "message")?, amend.unwrap_or(false))
                .await?;
            return done();
        }
        "index.resolve" => {
            repo(a)
                .await?
                .resolve(&arg::<Vec<String>>(a, "paths")?, &arg::<String>(a, "side")?)
                .await?;
            return done();
        }
        "op.abort" => {
            repo(a).await?.abort().await?;
            return done();
        }
        "op.continue" => {
            repo(a).await?.continue_op().await?;
            return done();
        }

        // ---- branches & history edits ----
        "branch.checkout" => {
            let kind: git::CheckoutKind = arg(a, "kind")?;
            repo(a)
                .await?
                .checkout(&arg::<String>(a, "target")?, kind)
                .await?;
            return done();
        }
        "branch.create" => {
            let start: Option<String> = opt(a, "start")?;
            let checkout: Option<bool> = opt(a, "checkout")?;
            repo(a)
                .await?
                .create_branch(
                    &arg::<String>(a, "name")?,
                    start.as_deref(),
                    checkout.unwrap_or(true),
                )
                .await?;
            return done();
        }
        "branch.delete" => {
            let force: Option<bool> = opt(a, "force")?;
            repo(a)
                .await?
                .delete_branch(&arg::<String>(a, "name")?, force.unwrap_or(false))
                .await?;
            return done();
        }
        "branch.rename" => {
            repo(a)
                .await?
                .rename_branch(&arg::<String>(a, "old")?, &arg::<String>(a, "new")?)
                .await?;
            return done();
        }
        "branch.setUpstream" => {
            let up: Option<String> = opt(a, "upstream")?;
            repo(a)
                .await?
                .set_upstream(&arg::<String>(a, "branch")?, up.as_deref())
                .await?;
            return done();
        }
        "branch.deleteRemote" => {
            repo(a)
                .await?
                .delete_remote_ref(
                    &arg::<String>(a, "remote")?,
                    &arg::<String>(a, "name")?,
                    token().as_deref(),
                )
                .await?;
            return done();
        }
        "branch.unreferenced" => json!(
            repo(a)
                .await?
                .unreferenced_commits(&arg::<String>(a, "rev")?)
                .await?
        ),
        "branch.fastForward" => {
            repo(a)
                .await?
                .fast_forward(&arg::<String>(a, "branch")?, &arg::<String>(a, "target")?)
                .await?;
            return done();
        }
        "history.merge" => {
            let no_ff: Option<bool> = opt(a, "noFf")?;
            repo(a)
                .await?
                .merge(&arg::<String>(a, "target")?, no_ff.unwrap_or(false))
                .await?;
            return done();
        }
        "history.rebase" => {
            repo(a).await?.rebase(&arg::<String>(a, "onto")?).await?;
            return done();
        }
        "history.cherryPick" => {
            let m: Option<bool> = opt(a, "isMerge")?;
            repo(a)
                .await?
                .cherry_pick(&arg::<String>(a, "hash")?, m.unwrap_or(false))
                .await?;
            return done();
        }
        "history.revert" => {
            let m: Option<bool> = opt(a, "isMerge")?;
            repo(a)
                .await?
                .revert(&arg::<String>(a, "hash")?, m.unwrap_or(false))
                .await?;
            return done();
        }
        "history.reset" => {
            repo(a)
                .await?
                .reset(&arg::<String>(a, "target")?, &arg::<String>(a, "mode")?)
                .await?;
            return done();
        }

        // ---- tags & stash ----
        "tag.create" => {
            let msg: Option<String> = opt(a, "message")?;
            repo(a)
                .await?
                .create_tag(
                    &arg::<String>(a, "name")?,
                    &arg::<String>(a, "target")?,
                    msg.as_deref(),
                )
                .await?;
            return done();
        }
        "tag.delete" => {
            repo(a)
                .await?
                .delete_tag(&arg::<String>(a, "name")?)
                .await?;
            return done();
        }
        "stash.save" => {
            let msg: Option<String> = opt(a, "message")?;
            let untracked: Option<bool> = opt(a, "includeUntracked")?;
            let staged: Option<bool> = opt(a, "stagedOnly")?;
            let keep_index: Option<bool> = opt(a, "keepIndex")?;
            let paths: Option<Vec<String>> = opt(a, "paths")?;
            repo(a)
                .await?
                .stash_push(&git::StashPush {
                    message: msg,
                    include_untracked: untracked.unwrap_or(true),
                    staged_only: staged.unwrap_or(false),
                    keep_index: keep_index.unwrap_or(false),
                    paths: paths.unwrap_or_default(),
                })
                .await?;
            return done();
        }
        "stash.branch" => {
            repo(a)
                .await?
                .stash_branch(&arg::<String>(a, "name")?, arg(a, "index")?)
                .await?;
            return done();
        }
        "history.mergeSquash" => {
            repo(a)
                .await?
                .merge_squash(&arg::<String>(a, "target")?)
                .await?;
            return done();
        }
        "files.ignore" => serde_json::to_value(
            repo(a)
                .await?
                .add_to_gitignore(&arg::<String>(a, "pattern")?)
                .await?,
        )?,
        "files.cleanPreview" => {
            let ignored: Option<bool> = opt(a, "ignored")?;
            serde_json::to_value(
                repo(a)
                    .await?
                    .clean_preview(ignored.unwrap_or(false))
                    .await?,
            )?
        }
        "files.clean" => {
            let ignored: Option<bool> = opt(a, "ignored")?;
            repo(a)
                .await?
                .clean_paths(&arg::<Vec<String>>(a, "paths")?, ignored.unwrap_or(false))
                .await?;
            return done();
        }
        "stash.rename" => {
            repo(a)
                .await?
                .stash_rename(arg(a, "index")?, &arg::<String>(a, "message")?)
                .await?;
            return done();
        }
        "stash.op" => {
            repo(a)
                .await?
                .stash_op(&arg::<String>(a, "op")?, arg(a, "index")?)
                .await?;
            return done();
        }

        // ---- remotes ----
        "remote.fetch" => {
            let remote: Option<String> = opt(a, "remote")?;
            repo(a)
                .await?
                .fetch(remote.as_deref(), token().as_deref())
                .await?;
            return done();
        }
        "remote.pull" => {
            let mode: Option<String> = opt(a, "mode")?;
            let mode = mode.unwrap_or_else(|| settings::load().pull_mode);
            let remote: Option<String> = opt(a, "remote")?;
            repo(a)
                .await?
                .pull(&mode, remote.as_deref(), token().as_deref())
                .await?;
            return done();
        }
        "remote.push" => {
            let req: git::PushRequest = opt(a, "request")?.unwrap_or_default();
            repo(a).await?.push(&req, token().as_deref()).await?;
            return done();
        }
        "remote.add" => {
            repo(a)
                .await?
                .add_remote(&arg::<String>(a, "name")?, &arg::<String>(a, "url")?)
                .await?;
            return done();
        }
        "remote.setUrl" => {
            repo(a)
                .await?
                .set_remote_url(
                    &arg::<String>(a, "name")?,
                    &arg::<String>(a, "url")?,
                    opt(a, "push")?.unwrap_or(false),
                )
                .await?;
            return done();
        }
        "remote.rename" => {
            repo(a)
                .await?
                .rename_remote(&arg::<String>(a, "from")?, &arg::<String>(a, "to")?)
                .await?;
            return done();
        }
        "remote.remove" => {
            repo(a)
                .await?
                .remove_remote(&arg::<String>(a, "name")?)
                .await?;
            return done();
        }

        // ---- GitHub ----
        "github.account" => match token() {
            None => Value::Null,
            Some(t) => match github::Api::new(t).user().await {
                Ok(u) => serde_json::to_value(u)?,
                // Token revoked or expired: behave as signed out.
                Err(Error::GitHub(msg)) if msg.contains("401") => Value::Null,
                Err(e) => return Err(e),
            },
        },
        // ---- in-app terminal ----
        "terminal.open" => {
            let cols: Option<u16> = opt(a, "cols")?;
            let rows: Option<u16> = opt(a, "rows")?;
            serde_json::to_value(terminal::open(
                &PathBuf::from(arg::<String>(a, "cwd")?),
                cols.unwrap_or(100),
                rows.unwrap_or(24),
            )?)?
        }
        "terminal.read" => serde_json::to_value(terminal::read(arg(a, "id")?)?)?,
        "terminal.font" => serde_json::to_value(terminal::font())?,
        "terminal.write" => {
            terminal::write(arg(a, "id")?, &arg::<String>(a, "data")?)?;
            return done();
        }
        "terminal.resize" => {
            terminal::resize(arg(a, "id")?, arg(a, "cols")?, arg(a, "rows")?)?;
            return done();
        }
        "terminal.close" => {
            terminal::close(arg(a, "id")?)?;
            return done();
        }

        // ---- GitLab ----
        "gitlab.account" => match gitlab::load_token()? {
            None => Value::Null,
            Some(t) => match gitlab::user(&t).await {
                Ok(u) => serde_json::to_value(u)?,
                Err(Error::GitHub(msg)) if msg.contains("401") => Value::Null,
                Err(e) => return Err(e),
            },
        },
        // Whether a token is stored at all (no network): tells "signed out" from "token rejected".
        "auth.storedTokens" => json!({
            "github": github::load_token()?.is_some(),
            "gitlab": gitlab::load_token()?.is_some(),
        }),
        "gitlab.signInToken" => {
            serde_json::to_value(gitlab::sign_in_with_token(&arg::<String>(a, "token")?).await?)?
        }
        "gitlab.importToken" => serde_json::to_value(gitlab::import_token().await?)?,
        "gitlab.signOut" => {
            gitlab::delete_token()?;
            return done();
        }
        "gitlab.repos" => {
            let page: Option<u32> = opt(a, "page")?;
            serde_json::to_value(gitlab::projects(page.unwrap_or(1)).await?)?
        }
        "gitlab.mergeRequests" => {
            serde_json::to_value(gitlab::merge_requests(&arg::<String>(a, "path")?).await?)?
        }
        "gitlab.createMergeRequest" => {
            let mr: gitlab::NewMergeRequest = arg(a, "mr")?;
            serde_json::to_value(gitlab::create_merge_request(&mr).await?)?
        }
        "github.importToken" => {
            let source: String = arg(a, "source")?;
            serde_json::to_value(github::import_token(&source).await?)?
        }
        "github.keys" => serde_json::to_value(github::Api::stored()?.keys().await?)?,
        "github.addKey" => serde_json::to_value(
            github::Api::stored()?
                .add_key(&arg::<String>(a, "title")?, &arg::<String>(a, "key")?)
                .await?,
        )?,
        "github.deleteKey" => {
            github::Api::stored()?.delete_key(arg(a, "id")?).await?;
            return done();
        }
        "github.signInToken" => {
            serde_json::to_value(github::sign_in_with_token(&arg::<String>(a, "token")?).await?)?
        }
        "github.deviceStart" => {
            let id: Option<String> = opt(a, "clientId")?;
            let id = id
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| settings::load().github_client_id);
            serde_json::to_value(github::device_start(&id).await?)?
        }
        "github.devicePoll" => {
            let id: Option<String> = opt(a, "clientId")?;
            let id = id
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| settings::load().github_client_id);
            serde_json::to_value(github::device_poll(&id, &arg::<String>(a, "deviceCode")?).await?)?
        }
        "github.signOut" => {
            github::delete_token()?;
            return done();
        }
        "github.repos" => {
            let page: Option<u32> = opt(a, "page")?;
            serde_json::to_value(github::Api::stored()?.repos(page.unwrap_or(1)).await?)?
        }
        // ---- Launchpad ----
        "launchpad.github" => serde_json::to_value(launchpad::github().await?)?,
        "launchpad.gitlab" => serde_json::to_value(launchpad::gitlab().await?)?,
        "github.pulls" => serde_json::to_value(
            github::Api::stored()?
                .pulls(&arg::<String>(a, "owner")?, &arg::<String>(a, "repo")?)
                .await?,
        )?,
        "github.mergeInfo" => serde_json::to_value(
            github::Api::stored()?
                .pull_merge_info(
                    &arg::<String>(a, "owner")?,
                    &arg::<String>(a, "repo")?,
                    arg::<u64>(a, "number")?,
                )
                .await?,
        )?,
        "github.mergePull" => {
            let m: github::MergeRequestArgs = arg(a, "merge")?;
            serde_json::to_value(github::Api::stored()?.merge_pull(&m).await?)?
        }
        "gitlab.mergeInfo" => serde_json::to_value(
            gitlab::merge_info(&arg::<String>(a, "path")?, arg::<u64>(a, "iid")?).await?,
        )?,
        "gitlab.mergeMergeRequest" => {
            let m: github::MergeRequestArgs = arg(a, "merge")?;
            serde_json::to_value(gitlab::merge_merge_request(&m).await?)?
        }
        "github.createPull" => {
            let pr: github::NewPullRequest = arg(a, "pr")?;
            serde_json::to_value(github::Api::stored()?.create_pull(&pr).await?)?
        }
        "github.createRepo" => {
            #[derive(Deserialize)]
            struct R {
                name: String,
                #[serde(default)]
                description: String,
                #[serde(default)]
                private: bool,
            }
            let r: R = serde_json::from_value(args.clone())?;
            serde_json::to_value(
                github::Api::stored()?
                    .create_repo(&r.name, &r.description, r.private)
                    .await?,
            )?
        }

        // ---- Help / support form ----
        "support.systemInfo" => serde_json::to_value(support::system_info())?,
        "support.send" => {
            support::send(&arg::<support::SupportRequest>(a, "request")?).await?;
            return done();
        }

        _ => return Err(Error::Invalid(format!("Unknown command {cmd}"))),
    })
}
