use crate::shell::ShellKind;

const RED: u32 = 31;
const GREEN: u32 = 32;
const BLUE: u32 = 34;

/// Renders the prompt segment showing the context, namespace and, when given, the depth.
///
/// Escape sequences are wrapped so that the shell does not count them in the prompt width.
pub fn render(context: &str, namespace: &str, depth: Option<u32>, shell: ShellKind) -> String {
    let mut parts = vec![color(shell, RED, context), color(shell, GREEN, namespace)];
    if let Some(depth) = depth {
        parts.push(color(shell, BLUE, &depth.to_string()));
    }
    format!("[{}]", parts.join("|"))
}

fn color(shell: ShellKind, color: u32, content: &str) -> String {
    let start = format!("\x1b[{color}m");
    let end = "\x1b[0m";
    match shell {
        // Readline markers; bash ignores \[ \] when they come from a command substitution.
        ShellKind::Bash => format!("\x01{start}\x02{content}\x01{end}\x02"),
        // zsh applies prompt expansion to the output, so a literal % has to be doubled.
        ShellKind::Zsh => format!("%{{{start}%}}{}%{{{end}%}}", content.replace('%', "%%")),
        ShellKind::Fish | ShellKind::Xonsh | ShellKind::Nu => format!("{start}{content}{end}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_bash() {
        assert_eq!(
            render("ctx", "ns", None, ShellKind::Bash),
            "[\x01\x1b[31m\x02ctx\x01\x1b[0m\x02|\x01\x1b[32m\x02ns\x01\x1b[0m\x02]"
        );
    }

    #[test]
    fn test_render_zsh_escapes_percent() {
        assert_eq!(
            render("100%", "ns", None, ShellKind::Zsh),
            "[%{\x1b[31m%}100%%%{\x1b[0m%}|%{\x1b[32m%}ns%{\x1b[0m%}]"
        );
    }

    #[test]
    fn test_render_fish_with_depth() {
        assert_eq!(
            render("ctx", "ns", Some(2), ShellKind::Fish),
            "[\x1b[31mctx\x1b[0m|\x1b[32mns\x1b[0m|\x1b[34m2\x1b[0m]"
        );
    }

    #[test]
    fn test_render_keeps_shell_syntax_literal() {
        let prompt = render("$(id) [a|b] \\w", "ns", None, ShellKind::Fish);
        assert!(prompt.contains("$(id) [a|b] \\w"));
    }
}
