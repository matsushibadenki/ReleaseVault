import { useState } from "react";
import { Download } from "lucide-react";
import type { FormValues, Row, T } from "./types";

export function ActionsTemplates({
  rows,
  t,
  busy,
  exportTemplate,
}: {
  rows: Row[];
  t: T;
  busy: boolean;
  exportTemplate: (data: FormValues) => void;
}) {
  const destinations = new Map<string, { repo: string; environment: string }>();
  for (const { actionsMapping: mapping } of rows) {
    if (!mapping) continue;
    const { repo, environment } = mapping;
    const id = JSON.stringify([repo.toLowerCase(), environment.toLowerCase()]);
    if (!destinations.has(id)) destinations.set(id, { repo, environment });
  }
  const [selection, select] = useState("");
  const [format, setFormat] = useState("dotenv");
  const selected = destinations.has(selection)
    ? selection
    : destinations.keys().next().value ?? "";
  const destination = destinations.get(selected);
  if (!destination) return null;

  return (
    <fieldset className="actions-template">
      <legend>{t("CI設定テンプレート", "CI setup templates", "CI 设置模板")}</legend>
      <div className="actions-template-controls">
        <select
          aria-label={t("書き出す登録先", "Export destination", "导出目标")}
          value={selected}
          onChange={(event) => select(event.target.value)}
          disabled={busy}
        >
          {[...destinations].map(([id, { repo, environment }]) => (
            <option key={id} value={id}>
              {repo} · {environment || t("リポジトリ全体", "Repository", "整个仓库")}
            </option>
          ))}
        </select>
        <select
          aria-label={t("書き出し形式", "Export format", "导出格式")}
          value={format}
          onChange={(event) => setFormat(event.target.value)}
          disabled={busy}
        >
          <option value="dotenv">.env.example</option>
          <option value="commands">{t("gh コマンド例", "gh command examples", "gh 命令示例")}</option>
          <option value="checklist">{t("登録チェックリスト", "Setup checklist", "设置清单")}</option>
        </select>
        <button type="button" disabled={busy} onClick={() => exportTemplate({ ...destination, kind: format })}>
          <Download size={14} aria-hidden="true" />
          {t("書き出す", "Export", "导出")}
        </button>
      </div>
    </fieldset>
  );
}
