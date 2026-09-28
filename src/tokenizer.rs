/// Tokenizes a DSL string taking into account single and double quotes and backslash escapes.
pub fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }

        let mut token = String::new();
        let mut in_quote = None;

        while let Some(&c) = chars.peek() {
            if let Some(q) = in_quote {
                chars.next();
                if c == '\\' {
                    if let Some(&escaped) = chars.peek() {
                        chars.next();
                        token.push(escaped);
                    }
                } else if c == q {
                    in_quote = None;
                } else {
                    token.push(c);
                }
            } else if c == '"' || c == '\'' {
                chars.next();
                in_quote = Some(c);
            } else if c.is_whitespace() {
                break;
            } else {
                chars.next();
                token.push(c);
            }
        }

        tokens.push(token);
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_basic() {
        let tokens = tokenize("create ticket 'Fix login bug' priority=high");
        assert_eq!(
            tokens,
            vec!["create", "ticket", "Fix login bug", "priority=high"]
        );
    }

    #[test]
    fn test_tokenize_quotes_and_escapes() {
        let tokens = tokenize(r#"dodaj zadanie "Błąd w \"autoryzacji\"" priority=critical"#);
        assert_eq!(
            tokens,
            vec!["dodaj", "zadanie", "Błąd w \"autoryzacji\"", "priority=critical"]
        );
    }
}
