use regex::Regex;
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <input_file> [output_file]", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let output_file = if args.len() >= 3 {
        args[2].clone()
    } else {
        format!("{}_converted.md", input_file.trim_end_matches(".md"))
    };

    let content = fs::read_to_string(input_file)?;
    let converted = convert_hugo_to_markdown(&content);

    fs::write(&output_file, converted)?;
    println!("Converted file saved to: {}", output_file);

    Ok(())
}

fn convert_hugo_to_markdown(content: &str) -> String {
    let mut result = Vec::new();
    let lines: Vec<&str> = content.lines().collect();

    let mut in_frontmatter = false;
    let mut frontmatter_count = 0;
    let mut in_code_block = false;
    let mut i = 0;

    // Compile regex patterns once
    let prism_start_re = Regex::new(r#"\{\{<\s*prism\s+lang="([^"]*)"[^>]*>\}\}"#).unwrap();
    let prism_end_re = Regex::new(r"\{\{<\s*/prism\s*>\}\}").unwrap();

    // Skip frontmatter (between first two --- markers)
    while i < lines.len() {
        let line = lines[i].trim();

        if line == "---" {
            frontmatter_count += 1;
            if frontmatter_count == 2 {
                i += 1;
                break;
            }
            in_frontmatter = true;
            i += 1;
            continue;
        }

        if in_frontmatter {
            i += 1;
            continue;
        }

        i += 1;
    }

    // Process the rest of the content
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();

        // Check for code block start
        if prism_start_re.is_match(trimmed) {
            in_code_block = true;
            // Convert the prism tag
            let converted = prism_start_re
                .replace(trimmed, |caps: &regex::Captures| format!("```{}", &caps[1]));
            result.push(converted.to_string());
            i += 1;
            continue;
        }

        // Check for code block end
        if prism_end_re.is_match(trimmed) {
            in_code_block = false;
            result.push("```".to_string());
            i += 1;
            continue;
        }

        // Inside code blocks, preserve original line exactly as is
        if in_code_block {
            result.push(line.to_string());
            i += 1;
            continue;
        }

        // Outside code blocks, trim and process
        let converted_line = process_line(trimmed);

        // Only add non-empty lines
        if !converted_line.trim().is_empty() {
            result.push(converted_line);
        } else if !result.is_empty() && !result.last().unwrap().is_empty() {
            // Add blank line only if previous line wasn't blank
            result.push(String::new());
        }

        i += 1;
    }

    // Clean up excessive whitespace
    cleanup_whitespace(&result)
}

fn process_line(line: &str) -> String {
    let mut result = line.to_string();

    // Convert Hugo alert shortcodes to Markdown blockquotes
    let alert_start_re =
        Regex::new(r#"\{\{%\s*alert\s+icon="([^"]*)"\s+context="([^"]*)"\s*%\}\}"#).unwrap();
    if alert_start_re.is_match(&result) {
        return "> **Note:**".to_string();
    }

    let alert_end_re = Regex::new(r"\{\{%\s*/alert\s*%\}\}").unwrap();
    if alert_end_re.is_match(&result) {
        return String::new();
    }

    // Convert Hugo figure shortcodes to Markdown images and remove leading /
    let figure_re = Regex::new(r#"\{\{<\s*figure\s+src="/?([^"]*)"\s*>\}\}"#).unwrap();
    result = figure_re
        .replace_all(&result, |caps: &regex::Captures| {
            format!("![Figure]({})", &caps[1])
        })
        .to_string();

    // Remove HTML div tags
    let div_start_re = Regex::new(r#"<div[^>]*>"#).unwrap();
    result = div_start_re.replace_all(&result, "").to_string();

    let div_end_re = Regex::new(r"</div>").unwrap();
    result = div_end_re.replace_all(&result, "").to_string();

    // Convert HTML paragraphs
    let p_start_re = Regex::new(r#"<p[^>]*>"#).unwrap();
    result = p_start_re.replace_all(&result, "").to_string();

    let p_end_re = Regex::new(r"</p>").unwrap();
    result = p_end_re.replace_all(&result, "").to_string();

    // Convert <span class="fw-bold"> to Markdown bold
    let span_bold_re = Regex::new(r#"<span class="fw-bold[^"]*">([^<]*)</span>"#).unwrap();
    result = span_bold_re.replace_all(&result, "**$1**").to_string();

    // Convert <code> tags to Markdown inline code
    let code_re = Regex::new(r"<code>([^<]*)</code>").unwrap();
    result = code_re.replace_all(&result, "`$1`").to_string();

    // Convert strong and em tags
    result = result.replace("<strong>", "**");
    result = result.replace("</strong>", "**");
    result = result.replace("<em>", "*");
    result = result.replace("</em>", "*");

    // Convert $$ to $ for math delimiters
    result = result.replace("$$", "$");

    result
}

fn cleanup_whitespace(lines: &[String]) -> String {
    let mut result = Vec::new();
    let mut prev_empty = false;

    for line in lines {
        let is_empty = line.trim().is_empty();

        // Skip if this is an empty line and the previous was also empty
        if is_empty {
            if !prev_empty {
                result.push(String::new());
                prev_empty = true;
            }
        } else {
            result.push(line.clone());
            prev_empty = false;
        }
    }

    // Remove trailing empty lines
    while result.last().map_or(false, |s| s.is_empty()) {
        result.pop();
    }

    result.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_convert_alert() {
        let input = "---\n---\n{{% alert icon=\"💡\" context=\"info\" %}}\nContent\n{{% /alert %}}";
        let output = convert_hugo_to_markdown(input);
        assert!(output.contains("> **Note:**"));
    }

    #[test]
    fn test_convert_figure_removes_leading_slash() {
        let input = r#"{{< figure src="/images/test.png" >}}"#;
        let output = process_line(input);
        assert_eq!(output, "![Figure](images/test.png)");
    }

    #[test]
    fn test_convert_span_bold() {
        let input = r#"<span class="fw-bold ">Figure 1:</span> Test caption"#;
        let output = process_line(input);
        assert_eq!(output, "**Figure 1:** Test caption");
    }

    #[test]
    fn test_convert_code_tag() {
        let input = r#"Using <code>tch</code> crate"#;
        let output = process_line(input);
        assert_eq!(output, "Using `tch` crate");
    }

    #[test]
    fn test_remove_leading_whitespace() {
        let input = "---
---
        ![Figure](images/test.png)
        **Figure 1:** Caption";
        let output = convert_hugo_to_markdown(input);
        // Should not have leading spaces
        assert!(!output.contains("        ![Figure]"));
        assert!(!output.contains("        **Figure"));
        // Should contain the content without spaces
        assert!(output.contains("![Figure](images/test.png)"));
        assert!(output.contains("**Figure 1:** Caption"));
    }

    #[test]
    fn test_preserve_code_block_indentation() {
        let input = r#"---
---
{{< prism lang="rust" >}}
fn main() {
    println!("Hello");
}
{{< /prism >}}"#;
        let output = convert_hugo_to_markdown(input);
        // Should preserve indentation inside code block
        assert!(output.contains("    println!(\"Hello\");"));
        assert!(output.contains("```rust"));
    }

    #[test]
    fn test_convert_math_delimiters() {
        let input = "This is a formula $$x^2 + y^2 = z^2$$ in text";
        let output = process_line(input);
        assert_eq!(output, "This is a formula $x^2 + y^2 = z^2$ in text");
    }
}
