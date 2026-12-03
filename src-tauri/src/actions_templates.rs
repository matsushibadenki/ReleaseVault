//! Render CI examples from mapping metadata. No key or decrypted value is needed.
use crate::{
    integrations::dest,
    model::{key_ok, Document, Scope},
    vault::R,
};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub enum Format {
    Dotenv,
    Commands,
    Checklist,
}
impl Format {
    pub fn parse(name: &str) -> R<Self> {
        match name {
            "dotenv" => Ok(Self::Dotenv),
            "commands" => Ok(Self::Commands),
            "checklist" => Ok(Self::Checklist),
            _ => Err("invalid".into()),
        }
    }

    pub fn file_name(self) -> &'static str {
        match self {
            Self::Dotenv => ".env.example",
            Self::Commands => "github-actions-commands.md",
            Self::Checklist => "github-actions-checklist.md",
        }
    }
}

pub fn render(
    d: &Document,
    scope: &Scope,
    repo: &str,
    env: &str,
    format: Format,
    language: &str,
) -> R<String> {
    let target = dest(repo, env)?;
    let scope_label = if env.is_empty() { "Repository" } else { env };
    let translate = |ja, en, zh| match language {
        "ja" => ja,
        "zh" => zh,
        _ => en,
    };
    let note = translate(
        "プレースホルダーのみ。実際の値はGitHubまたは安全なローカル入力から登録してください。",
        "Placeholders only. Set actual values in GitHub or provide them from a secure local input.",
        "仅含占位符。请在 GitHub 中设置实际值，或从安全的本地输入提供值。",
    );
    let mut output = match format {
        Format::Dotenv => format!("# {target} / {scope_label}\n# {note}\n"),
        Format::Commands => format!(
            "# GitHub Actions · {target} / {scope_label}\n\n{note}\n\n{}\n\n```sh\n",
            translate(
                "実行する前に登録先を確認し、各コマンドの入力ファイルを差し替えてください。",
                "Before running these examples, verify the destination and replace each input file placeholder.",
                "运行示例前，请确认目标并替换每个输入文件占位符。",
            ),
        ),
        Format::Checklist => format!("# GitHub Actions · {target} / {scope_label}\n\n{note}\n\n"),
    };
    let mut count = 0;
    for def in d.defs(scope)? {
        let key = &def.key;
        if !key_ok(key) || key == "APPLE_ACCOUNT_PASSWORD" {
            continue;
        }
        if !d
            .actions_mapping(scope, key)
            .is_some_and(|mapping| mapping.matches_destination(repo, env))
        {
            continue;
        }
        let name = d.actions_name(scope, key, repo, env)?;
        let secret = def.kind == "secret";
        let kind = if secret { "Secret" } else { "Variable" };
        match format {
            Format::Dotenv => {
                writeln!(output, "# GitHub {kind}: {name}").unwrap();
                writeln!(output, "{key}=REPLACE_ME").unwrap();
            }
            Format::Commands => {
                let command = if secret { "secret" } else { "variable" };
                write!(output, "gh {command} set {name} --repo '{target}'").unwrap();
                if !env.is_empty() {
                    write!(output, " --env '{env}'").unwrap();
                }
                writeln!(output, " < 'REPLACE_WITH_{key}_INPUT_FILE'").unwrap();
            }
            Format::Checklist => {
                writeln!(output, "- [ ] {kind} `{name}` ← `{key}`").unwrap();
            }
        }
        count += 1;
    }
    if count == 0 {
        return Err("actions-templates-empty".into());
    }
    if matches!(format, Format::Commands) {
        output.push_str("```\n");
    }
    Ok(output)
}
