import { useState } from "react";
import { ArrowUpRight, ChevronRight, Info, Settings2 } from "lucide-react";
import { credentialName, targets } from "./guide";
import type { ReadinessChannel, ReadinessIssue, Scope, Sheet, T } from "./types";

const issues = ["missing", "expired", "soon", "invalid"] as const;
const priority: ReadinessIssue[] = ["invalid", "expired", "missing", "soon"];
const environments = ["Production", "Staging", "Development"];

function summarize(channel: ReadinessChannel) {
  const counts = { missing: 0, expired: 0, soon: 0, invalid: 0 };
  for (const item of channel.items) {
    for (const issue of item.issues) counts[issue] += 1;
  }
  return { channel, counts, attention: issues.some((issue) => counts[issue] > 0) };
}

export function ReadinessOverview({
  snap,
  t,
  open,
  edit,
}: {
  snap: Sheet;
  t: T;
  open: (scope: Scope, field?: string) => void;
  edit: (scope: Scope) => void;
}) {
  const [environment, setEnvironment] = useState(snap.scope.env);
  const [project, setProject] = useState("");
  const [target, setTarget] = useState("");
  const [attentionOnly, setAttentionOnly] = useState(false);
  const channels = snap.readinessOverview?.channels ?? [];
  const availableTargets = [...new Set(channels.map(({ scope }) => scope.target))];
  const labels: Record<ReadinessIssue, string> = {
    missing: t("必須の未登録", "Required missing", "必填未配置"),
    expired: t("期限切れ", "Expired", "已过期"),
    soon: t("期限間近", "Due soon", "即将到期"),
    invalid: t("無効", "Invalid", "无效"),
  };
  const visible = channels
    .filter(({ scope }) =>
      (!environment || scope.env === environment) &&
      (!project || String(scope.project) === project) &&
      (!target || scope.target === target),
    )
    .map(summarize)
    .filter(({ attention }) => !attentionOnly || attention)
    .sort((a, b) => {
      for (const issue of priority) {
        if (a.counts[issue] !== b.counts[issue]) return b.counts[issue] - a.counts[issue];
      }
      return 0;
    });

  return (
    <section className="expiry-overview" aria-label={t("配布の準備状況", "Release readiness", "发布准备情况")}>
      <div className="expiry-filters">
        <select aria-label={t("環境", "Environment", "环境")}
          value={environment} onChange={(event) => setEnvironment(event.target.value)}>
          <option value="">{t("すべての環境", "All environments", "所有环境")}</option>
          {environments.map((env) => <option key={env}>{env}</option>)}
        </select>
        <select aria-label={t("プロジェクト", "Project", "项目")}
          value={project} onChange={(event) => setProject(event.target.value)}>
          <option value="">{t("すべてのプロジェクト", "All projects", "所有项目")}</option>
          {snap.projects.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}
        </select>
        <select aria-label={t("配布先", "Distribution target", "分发渠道")}
          value={target} onChange={(event) => setTarget(event.target.value)}>
          <option value="">{t("すべての配布先", "All distribution targets", "所有分发渠道")}</option>
          {availableTargets.map((id) => <option key={id} value={id}>{targets[id] ?? id}</option>)}
        </select>
        <label className="readiness-filter">
          <input type="checkbox" checked={attentionOnly}
            onChange={(event) => setAttentionOnly(event.target.checked)} />
          {t("要確認のみ", "Needs review only", "仅显示待检查")}
        </label>
      </div>
      <small className="expiry-context">
        <span title={t(
          "配布先ごとの基本項目と、利用が確認できた方式の必須項目を集計します。保存済みの期限とAppleの無効状態に基づきます。",
          "Counts baseline items and requirements for detected setups. Based on recorded expiry dates and Apple invalidity checks.",
          "统计基本项目和已检测到的方式所需的项目。依据已保存的到期日期与 Apple 无效状态。",
        )}><Info size={13} /></span>
        {t("基準日", "As of", "基准日期")} · {snap.readinessOverview?.as_of ?? "—"}
        {" · "}{t("期限間近は今日から30日以内", "Due soon means within 30 days", "距到期日 30 天以内")}
      </small>
      <div className="expiry-list">
        {!visible.length && (
          <p className="empty">{t("該当する配布先はありません。", "No matching distribution targets.", "没有符合条件的分发渠道。")}</p>
        )}
        {visible.map(({ channel, counts, attention }) => {
          const { scope } = channel;
          const required = channel.items.filter((item) => item.requirement !== "optional").length;
          const details = [...channel.items].sort((a, b) => Number(!a.issues.length) - Number(!b.issues.length));
          return (
            <details className="readiness-card" key={JSON.stringify([scope.project, scope.target, scope.env])}>
              <summary>
                <ChevronRight className="readiness-chevron" size={15} aria-hidden="true" />
                <div className="readiness-heading">
                  <strong>{channel.project}</strong>
                  <small>{targets[scope.target] ?? scope.target} · {scope.env}</small>
                </div>
                <div className="readiness-counts">
                  {issues.filter((issue) => issue !== "invalid" || counts.invalid > 0).map((issue) => (
                    <span key={issue} className={`readiness-count ${counts[issue] ? `readiness-${issue}` : ""}`}>
                      {labels[issue]} <b>{counts[issue]}</b>
                    </span>
                  ))}
                </div>
              </summary>
              <div className="readiness-details">
                <div className="readiness-tools">
                  <small>{required
                    ? t(`必須 ${required} 件`, `${required} required`, `${required} 个必填项`)
                    : t("既定の必須項目なし", "No baseline requirements", "无默认必填项")}
                    {!attention && required > 0 && (
                      <> · {t("記録上の要確認なし", "No recorded issues", "没有已记录的问题")}</>
                    )}
                  </small>
                  <div className="btnrow">
                    <button type="button" onClick={() => edit(scope)}>
                      <Settings2 size={14} />{t("チェック設定", "Checklist settings", "检查清单设置")}
                    </button>
                    <button type="button" onClick={() => open(scope)}>
                      <ArrowUpRight size={14} />{t("資格情報シートを開く", "Open credential sheet", "打开凭据表")}
                    </button>
                  </div>
                </div>
                {details.map((item) => (
                  <button className="readiness-item" key={item.key} type="button" onClick={() => open(scope, item.key)}>
                    <span className="readiness-heading">
                      <strong>{credentialName(item, t)}</strong>
                      <code>{item.key}{item.actions_name && ` · Actions: ${item.actions_name}`}</code>
                    </span>
                    <span className="readiness-counts">
                      {item.issues.map((issue) => (
                        <span key={issue} className={`readiness-count readiness-${issue}`}>{labels[issue]}</span>
                      ))}
                      {item.requirement === "conditional" && (
                        <small>{t("利用条件で必須", "Required for this setup", "此配置下必填")}</small>
                      )}
                      {item.expires && <time dateTime={item.expires}>{item.expires}</time>}
                      {!item.issues.length && !item.expires && (
                        <small>{item.present
                          ? t("設定済", "Configured", "已配置")
                          : t("任意・未登録", "Optional · missing", "可选 · 未配置")}</small>
                      )}
                      <ArrowUpRight size={14} aria-hidden="true" />
                    </span>
                  </button>
                ))}
              </div>
            </details>
          );
        })}
      </div>
    </section>
  );
}
