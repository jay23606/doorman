//! How Windows starts a browser apart from Doorman.

use std::process::{Command, Stdio};

/// A browser that was not running starts as our child: keep it from writing
/// to the console Doorman was run from.
pub(super) fn detach(command: &mut Command) {
    command.stdin(Stdio::null());
    command.stdout(Stdio::null()).stderr(Stdio::null());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silences_what_it_launches() {
        let mut noisy = Command::new("cmd");
        noisy.args(["/c", "echo out & echo err 1>&2"]);
        detach(&mut noisy);
        let output = noisy.output().unwrap();
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }
}
