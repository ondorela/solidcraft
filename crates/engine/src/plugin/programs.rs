//! Programs a plugin's package carries and may start (`plugin.run-program`; ondorela/solidcraft
//! fork). A program runs outside the plugin's sandbox with the user's rights, so it is held to what
//! the user approved at install: its manifest names it with the SHA-256 of its file
//! (`runtime.permissions.programs`), the install refuses a package whose file differs, the user
//! approves it by name, and the file is hashed again before every start. A run may give it one
//! argument: a file in a folder granted to the plugin (`grant:<name>/…`, for reading or for
//! writing: a program typically opens what the plugin wrote there). Read entries, listeners and
//! workspace hooks may not start programs.
//!
//! A plugin's file writes are published when its run commits, so a program is started then: the
//! call checks everything it can (the program approved, its file unchanged, its argument in a
//! granted folder) and the program starts once the run has committed and its files are in place.
//! A run that fails starts nothing.

use craft_plugin::{CommandSchema, Effect, FileGrant, HostError, ProgramPermission};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// The command a plugin calls to start one of its programs.
pub const COMMAND: &str = "plugin.run-program";

/// The command as the running plugin's catalog lists it, when it has approved programs. An edit
/// command, so read entries may not call it.
pub fn schema() -> CommandSchema {
    CommandSchema {
        name: COMMAND.into(),
        input_schema: json!({
            "type": "object",
            "properties": {
                "program": {"type": "string", "description": "a name from runtime.permissions.programs"},
                "file": {"type": "string", "description": "its one argument: grant:<folder>/<path>, a file in a folder granted to the plugin"}
            },
            "required": ["program"],
            "additionalProperties": false
        }),
        output_schema: json!({
            "type": "object",
            "properties": {"program": {"type": "string"}, "pid": {"type": "integer"}, "file": {"type": ["string", "null"]}}
        }),
        effect: Effect::Edit,
        group: None,
    }
}

/// The largest program file the host hashes and starts.
const MAX_PROGRAM_BYTES: u64 = 256 << 20;

/// The most starts one run may ask for.
const MAX_STARTS: usize = 4;

/// The running plugin's approved programs and the starts its run asked for, made when it commits.
#[derive(Clone, Debug, Default)]
pub struct Programs {
    pub approved: Vec<Program>,
    /// The names the manifest asks for, approved or not (a refusal names what to do).
    requested: Vec<String>,
    pending: Vec<(Program, Option<PathBuf>)>,
}

impl Programs {
    pub fn new(approved: Vec<Program>, requested: Vec<String>) -> Programs {
        Programs { approved, requested, pending: Vec::new() }
    }
    /// Whether the command is offered: the manifest asks for programs (approved or not, so that
    /// a call for one not approved is refused with its name and what to do).
    pub fn is_empty(&self) -> bool {
        self.requested.is_empty() && self.approved.is_empty()
    }
    /// `plugin.run-program`: checks the call now (refusals reach the plugin) and keeps the start
    /// for the commit.
    pub fn ask(&mut self, granted: &[FileGrant], params: &Value) -> Result<Value, HostError> {
        if let Some(name) = params.get("program").and_then(Value::as_str)
            && self.requested.iter().any(|r| r == name)
            && !self.approved.iter().any(|p| p.permission.name == name)
        {
            return Err(denied(format!(
                "the program `{name}` of this plugin was not approved when it was installed: install the plugin again and allow `{name}` (it runs outside the sandbox with your rights)"
            )));
        }
        let (program, file) = resolve(&self.approved, granted, params)?;
        check(&program)?;
        if self.pending.len() >= MAX_STARTS {
            return Err(failed(format!("a run starts at most {MAX_STARTS} programs")));
        }
        let reply = json!({"program": program.permission.name, "file": file.as_ref().map(|f| f.to_string_lossy().into_owned()), "starts": "when the run has finished"});
        self.pending.push((program, file));
        Ok(reply)
    }
    /// The run did not commit: nothing starts.
    pub fn drop_pending(&mut self) {
        self.pending.clear();
    }
    /// The run committed and its files are published: start what it asked for. A start that fails
    /// now (the program changed, its file gone) is logged: the run has already finished.
    pub fn start_pending(&mut self) -> Vec<Result<u32, HostError>> {
        std::mem::take(&mut self.pending)
            .into_iter()
            .map(|(program, file)| {
                let started = start(&program, file.as_deref());
                match &started {
                    Ok(pid) => log::info!("{COMMAND}: started {} (pid {pid})", program.file.display()),
                    Err(error) => log::warn!("{COMMAND}: {error}"),
                }
                started
            })
            .collect()
    }
}

/// An approved program of the running plugin: its manifest entry and where its file is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub permission: ProgramPermission,
    pub file: PathBuf,
}

/// The running plugin's programs the user approved, with their files in the package folder `dir`.
pub fn approved(requested: &[ProgramPermission], granted: &std::collections::BTreeSet<String>, dir: Option<&Path>) -> Vec<Program> {
    let Some(dir) = dir else { return Vec::new() };
    requested
        .iter()
        .filter(|p| granted.contains(&p.name) && craft_plugin::valid_package_path(&p.path))
        .map(|p| Program { permission: p.clone(), file: p.path.split('/').fold(dir.to_path_buf(), |path, part| path.join(part)) })
        .collect()
}

fn denied(why: impl Into<String>) -> HostError {
    HostError::PermissionDenied { permission: format!("{COMMAND}: {}", why.into()) }
}

fn failed(why: impl Into<String>) -> HostError {
    HostError::CommandFailed { command: COMMAND.into(), reason: why.into() }
}

/// The SHA-256 of the file at `path`, lowercase hexadecimal, read in pieces.
fn sha256(path: &Path) -> std::io::Result<String> {
    use sha2::Digest;
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    if file.metadata()?.len() > MAX_PROGRAM_BYTES {
        return Err(std::io::Error::other(format!("larger than {} MiB", MAX_PROGRAM_BYTES >> 20)));
    }
    let mut digest = sha2::Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
    }
    Ok(format!("{:x}", digest.finalize()))
}

/// What `params` asks: the program's name and the path of its argument, if any (`file`, written
/// `grant:<name>/…` in a folder of `granted`).
pub fn resolve(programs: &[Program], granted: &[FileGrant], params: &Value) -> Result<(Program, Option<PathBuf>), HostError> {
    let fields = params.as_object().ok_or_else(|| failed("params must be an object {program, file?}"))?;
    if let Some(unknown) = fields.keys().find(|k| !matches!(k.as_str(), "program" | "file")) {
        return Err(failed(format!("unknown field `{unknown}`: it takes `program` and `file`")));
    }
    let name = fields.get("program").and_then(Value::as_str).ok_or_else(|| failed("`program` (the name in the manifest's programs) is required"))?;
    let program = programs.iter().find(|p| p.permission.name == name).cloned().ok_or_else(|| {
        let names: Vec<&str> = programs.iter().map(|p| p.permission.name.as_str()).collect();
        denied(format!(
            "`{name}` is not a program this plugin may start (approved: {}); the manifest's runtime.permissions.programs names them and the install approves them",
            if names.is_empty() { "none".to_string() } else { names.join(", ") }
        ))
    })?;
    let file = match fields.get("file") {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) => {
            let named: Vec<(&str, &Path)> = granted.iter().filter(|g| g.read || g.write).map(|g| (g.name.as_str(), g.folder.as_path())).collect();
            let path = solidcraft_io::vfs::grant_path(text, &named)
                .ok_or_else(|| denied("`file` must name a file in a granted folder as grant:<name>/<path>"))?
                .map_err(|e| denied(e.to_string()))?;
            let path = PathBuf::from(path);
            // The run may write it now: it must be in place when the program starts.
            if path.exists() && !path.is_file() {
                return Err(failed(format!("`file` {} is not a file", path.display())));
            }
            Some(path)
        }
        Some(_) => return Err(failed("`file` must be a string grant:<name>/<path>")),
    };
    Ok((program, file))
}

/// Whether `program`'s file is still the one approved.
fn check(program: &Program) -> Result<(), HostError> {
    let actual = sha256(&program.file).map_err(|e| failed(format!("could not read {}: {e}", program.file.display())))?;
    if actual != program.permission.sha256 {
        return Err(denied(format!(
            "{} is not the program that was approved (its SHA-256 changed since the install): install the plugin again",
            program.file.display()
        )));
    }
    Ok(())
}

/// Starts `program` with `file` as its one argument, after checking its file is still the one
/// approved and the argument is a file. It is not waited for: its process id.
pub fn start(program: &Program, file: Option<&Path>) -> Result<u32, HostError> {
    check(program)?;
    if let Some(file) = file
        && !file.is_file()
    {
        return Err(failed(format!("`file` {} is not a file", file.display())));
    }
    let mut command = std::process::Command::new(&program.file);
    if let Some(file) = file {
        command.arg(file);
    }
    if let Some(dir) = program.file.parent() {
        command.current_dir(dir);
    }
    command.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    let child = command.spawn().map_err(|e| failed(format!("could not start {}: {e}", program.file.display())))?;
    Ok(child.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(dir: &Path, bytes: &[u8]) -> Program {
        use sha2::Digest;
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin").join("viewer.exe"), bytes).unwrap();
        let permission = ProgramPermission {
            name: "viewer".into(),
            path: "bin/viewer.exe".into(),
            sha256: format!("{:x}", sha2::Sha256::digest(bytes)),
        };
        approved(&[permission], &["viewer".to_string()].into_iter().collect(), Some(dir)).remove(0)
    }

    #[test]
    fn only_approved_programs_resolve_and_their_argument_stays_in_a_granted_folder() {
        let dir = tempfile::tempdir().unwrap();
        let viewer = program(dir.path(), b"not really a program");
        assert_eq!(viewer.file, dir.path().join("bin").join("viewer.exe"));
        // not approved by name: none
        let unapproved = approved(&[viewer.permission.clone()], &Default::default(), Some(dir.path()));
        assert!(unapproved.is_empty());
        let out = tempfile::tempdir().unwrap();
        std::fs::write(out.path().join("a.fcsim"), b"{}").unwrap();
        let grant = |read| FileGrant { name: "nc".into(), folder: out.path().to_path_buf(), read, write: true };
        let programs = vec![viewer.clone()];
        let (p, file) = resolve(&programs, &[grant(true)], &json!({"program": "viewer", "file": "grant:nc/a.fcsim"})).unwrap();
        assert_eq!(p, viewer);
        assert_eq!(file.unwrap(), out.path().join("a.fcsim"));
        let (_, none) = resolve(&programs, &[grant(true)], &json!({"program": "viewer"})).unwrap();
        assert!(none.is_none());
        // a file the run writes now (published when it commits)
        assert!(resolve(&programs, &[grant(true)], &json!({"program": "viewer", "file": "grant:nc/later.fcsim"})).is_ok());
        // another name, a folder not granted, a path out of the folder, a folder, other fields
        std::fs::create_dir(out.path().join("sub")).unwrap();
        for params in [
            json!({"program": "other"}),
            json!({"program": "viewer", "file": "grant:other/a.fcsim"}),
            json!({"program": "viewer", "file": "grant:nc/../a.fcsim"}),
            json!({"program": "viewer", "file": "grant:nc/sub"}),
            json!({"program": "viewer", "file": "C:/Windows/win.ini"}),
            json!({"program": "viewer", "args": ["--x"]}),
        ] {
            assert!(resolve(&programs, &[grant(true)], &params).is_err(), "{params}");
        }
        // a folder granted for writing only: the plugin wrote the file there
        assert!(resolve(&programs, &[grant(false)], &json!({"program": "viewer", "file": "grant:nc/a.fcsim"})).is_ok());
        assert!(resolve(&[], &[grant(true)], &json!({"program": "viewer"})).is_err());
    }

    #[test]
    fn a_program_whose_file_changed_since_the_install_is_not_started() {
        let dir = tempfile::tempdir().unwrap();
        let viewer = program(dir.path(), b"approved bytes");
        let out = tempfile::tempdir().unwrap();
        let grant = [FileGrant { name: "nc".into(), folder: out.path().to_path_buf(), read: false, write: true }];
        // asked during the run: checked, kept; nothing started before the commit
        let mut programs = Programs::new(vec![viewer.clone()], vec!["viewer".into()]);
        let reply = programs.ask(&grant, &json!({"program": "viewer", "file": "grant:nc/a.fcsim"})).unwrap();
        assert_eq!(reply["starts"], "when the run has finished");
        // the run failed: nothing starts
        programs.drop_pending();
        assert!(programs.start_pending().is_empty());
        // changed after the ask: refused at the start; changed before: refused at the ask
        programs.ask(&grant, &json!({"program": "viewer"})).unwrap();
        std::fs::write(&viewer.file, b"other bytes").unwrap();
        let started = programs.start_pending();
        assert!(matches!(&started[..], [Err(e)] if e.to_string().contains("not the program that was approved")), "{started:?}");
        let error = programs.ask(&grant, &json!({"program": "viewer"})).unwrap_err().to_string();
        assert!(error.contains("not the program that was approved"), "{error}");
        let error = start(&viewer, None).unwrap_err().to_string();
        assert!(error.contains("not the program that was approved"), "{error}");
    }

    /// The argument must be a file when the program starts (the run that was to write it may
    /// have written something else), and a run asks for at most 4 starts.
    #[test]
    fn the_argument_is_a_file_at_the_start_and_a_run_starts_at_most_four() {
        let dir = tempfile::tempdir().unwrap();
        let viewer = program(dir.path(), b"approved bytes");
        let out = tempfile::tempdir().unwrap();
        let missing = out.path().join("never-written.fcsim");
        let error = start(&viewer, Some(&missing)).unwrap_err().to_string();
        assert!(error.contains("is not a file"), "{error}");
        let grant = [FileGrant { name: "nc".into(), folder: out.path().to_path_buf(), read: false, write: true }];
        let mut programs = Programs::new(vec![viewer], vec!["viewer".into()]);
        for _ in 0..4 {
            programs.ask(&grant, &json!({"program": "viewer", "file": "grant:nc/never-written.fcsim"})).unwrap();
        }
        assert!(programs.ask(&grant, &json!({"program": "viewer"})).is_err());
        // all four refused at the start: their file was never written; nothing ran
        assert!(programs.start_pending().iter().all(|s| s.as_ref().is_err_and(|e| e.to_string().contains("is not a file"))));
    }

    /// A program the manifest asks for but the user did not approve: the command is offered and
    /// refuses it by name, saying what to do; an unknown name is refused as before.
    #[test]
    fn a_program_not_approved_is_refused_by_name() {
        let out = tempfile::tempdir().unwrap();
        let grant = [FileGrant { name: "nc".into(), folder: out.path().to_path_buf(), read: false, write: true }];
        let mut programs = Programs::new(Vec::new(), vec!["viewer".into()]);
        assert!(!programs.is_empty(), "offered");
        let error = programs.ask(&grant, &json!({"program": "viewer"})).unwrap_err().to_string();
        assert!(error.contains("`viewer`") && error.contains("not approved") && error.contains("install the plugin again"), "{error}");
        let error = programs.ask(&grant, &json!({"program": "other"})).unwrap_err().to_string();
        assert!(error.contains("not a program this plugin may start"), "{error}");
        assert!(programs.start_pending().is_empty());
        assert!(Programs::default().is_empty(), "not offered to a plugin with no programs");
    }
}
