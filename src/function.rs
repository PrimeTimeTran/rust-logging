use std::{
	io::{self, IsTerminal},
	path::{Path, PathBuf},
};

pub fn resolve_source_path(file: &str) -> Option<PathBuf> {
	let path = Path::new(file);

	if path.is_absolute() {
		return path.canonicalize().ok();
	}

	// Search from the crate directory upward.
	let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));

	manifest_dir
		.ancestors()
		.map(|ancestor| ancestor.join(path))
		.find(|candidate| candidate.is_file())
		.and_then(|candidate| candidate.canonicalize().ok())
}

pub fn supports_color() -> bool {
	io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}

pub fn supports_stderr_color() -> bool {
	io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none()
}
