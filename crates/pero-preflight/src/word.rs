//! The first word of a command text, and whether it plainly names a program.

/// The words that the check never looks up: the reserved words of the shell language and the
/// builtins of bash, dash and the shell of BusyBox, as far as they are made of plain
/// characters. A word is compared with them byte for byte.
const SHELL_WORDS: [&str; 78] = [
    ".",
    "alias",
    "bg",
    "bind",
    "break",
    "builtin",
    "caller",
    "case",
    "cd",
    "chdir",
    "command",
    "compgen",
    "complete",
    "compopt",
    "continue",
    "coproc",
    "declare",
    "dirs",
    "disown",
    "do",
    "done",
    "echo",
    "elif",
    "else",
    "enable",
    "esac",
    "eval",
    "exec",
    "exit",
    "export",
    "false",
    "fc",
    "fg",
    "fi",
    "for",
    "function",
    "getopts",
    "hash",
    "help",
    "history",
    "if",
    "in",
    "jobs",
    "kill",
    "let",
    "local",
    "logout",
    "mapfile",
    "popd",
    "printf",
    "pushd",
    "pwd",
    "read",
    "readarray",
    "readonly",
    "return",
    "select",
    "set",
    "shift",
    "shopt",
    "sleep",
    "source",
    "suspend",
    "test",
    "then",
    "time",
    "times",
    "trap",
    "true",
    "type",
    "typeset",
    "ulimit",
    "umask",
    "unalias",
    "unset",
    "until",
    "wait",
    "while",
];

/// True for a character that a program word is made of.
fn is_plain(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.' | '/' | '+')
}

/// The program word of a command text: its first word, when the text plainly names a
/// program, and `None` otherwise.
///
/// The blanks and line feeds at the start are passed over, and the word is the longest run of
/// plain characters that follows. It is a program word when it is not empty, stands alone
/// (the text ends after it, or a space, a tab or a line feed follows), is not followed by a
/// `(` after spaces and tabs, does not start with `-` or `+`, has no `..` part and is no
/// shell word.
pub(crate) fn program_word(text: &str) -> Option<&str> {
    let text = text.trim_start_matches([' ', '\t', '\n']);
    let end = text
        .find(|character| !is_plain(character))
        .unwrap_or(text.len());
    let (word, after) = text.split_at(end);
    if word.is_empty() {
        return None;
    }
    if !(after.is_empty() || after.starts_with([' ', '\t', '\n'])) {
        return None;
    }
    if after.trim_start_matches([' ', '\t']).starts_with('(') {
        return None;
    }
    if word.starts_with(['-', '+']) {
        return None;
    }
    if word.split('/').any(|part| part == "..") {
        return None;
    }
    if SHELL_WORDS.contains(&word) {
        return None;
    }
    Some(word)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The words of section 5.3 of the specification, as its table has them.
    const SECTION_5_3: &str = "
.         alias     bg        bind      break     builtin   caller    case
cd        chdir     command   compgen   complete  compopt   continue  coproc
declare   dirs      disown    do        done      echo      elif      else
enable    esac      eval      exec      exit      export    false     fc
fg        fi        for       function  getopts   hash      help      history
if        in        jobs      kill      let       local     logout    mapfile
popd      printf    pushd     pwd       read      readarray readonly  return
select    set       shift     shopt     sleep     source    suspend   test
then      time      times     trap      true      type      typeset   ulimit
umask     unalias   unset     until     wait      while
";

    /// Case 111.
    #[test]
    fn the_shell_words_are_the_78_of_the_specification() {
        let expected: Vec<&str> = SECTION_5_3.split_whitespace().collect();
        assert_eq!(expected.len(), 78);
        assert_eq!(SHELL_WORDS.as_slice(), expected.as_slice());
        let distinct: BTreeSet<&str> = SHELL_WORDS.iter().copied().collect();
        assert_eq!(distinct.len(), 78);
        for word in SHELL_WORDS {
            assert!(word.chars().all(is_plain), "{word:?} is not a plain word");
        }
    }

    /// Case 112, the texts of case 37.
    #[test]
    fn the_first_word_is_the_program() {
        for text in [
            "nope",
            "nope --x",
            "nope\n",
            "nope\targ",
            "\n\n \t nope",
            "nope ; echo",
            "nope | cat",
            "nope a\nother b\n",
        ] {
            assert_eq!(program_word(text), Some("nope"), "{text:?}");
        }
    }

    /// Case 112, the texts of case 38.
    #[test]
    fn plain_words_that_are_no_shell_words() {
        for (text, word) in [
            ("2 >x", "2"),
            ("g++ x", "g++"),
            ("a.b-c_d+e", "a.b-c_d+e"),
            ("env A=1 nope", "env"),
            ("sh -c true", "sh"),
            ("Echo hi", "Echo"),
            ("EXEC nope", "EXEC"),
            ("echo2", "echo2"),
            ("exec.sh", "exec.sh"),
            ("./echo", "./echo"),
            ("bin/exec x", "bin/exec"),
            ("/bin/sh -c x", "/bin/sh"),
            ("nope\n(", "nope"),
        ] {
            assert_eq!(program_word(text), Some(word), "{text:?}");
        }
    }

    /// Case 112, the texts of case 39.
    #[test]
    fn texts_whose_first_word_does_not_stand_alone() {
        for text in [
            "A=1 nope",
            "nope=1",
            "\"nope\" x",
            "'nope' x",
            "$TOOL x",
            "nope$X y",
            "nope;echo",
            "nope|cat",
            "nope&&tool",
            "nope>out",
            "nope () { :; }; nope",
            "nope() { :; }; nope",
            "nope\t(",
            "# c\nnope",
            "(nope)",
            "{ nope; }",
            "! nope",
            "~/bin/nope",
            "nope*",
            "no\\pe",
            ": nope",
            "a:b",
        ] {
            assert_eq!(program_word(text), None, "{text:?}");
        }
    }

    /// Case 112, the texts of case 40.
    #[test]
    fn words_that_are_no_program_and_characters_that_are_not_plain() {
        for text in [
            "-x",
            "+x",
            "-x nope",
            "..",
            "../x/run",
            "x/../run",
            "nope\r",
            "nope\r\nother",
            "n\u{E9}pe",
            "\u{A0}nope",
            "\u{C}nope",
            "nope\u{B}x",
            "to\0ol",
            "",
            "  ",
        ] {
            assert_eq!(program_word(text), None, "{text:?}");
        }
    }

    /// Case 112, the texts of case 41.
    #[test]
    fn a_shell_word_is_never_a_program_word() {
        for word in SECTION_5_3.split_whitespace() {
            assert_eq!(program_word(word), None, "{word:?}");
            let with_argument = format!("{word} x");
            assert_eq!(program_word(&with_argument), None, "{with_argument:?}");
        }
    }
}
