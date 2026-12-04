import { useEffect, useState } from "react";
import { ArrowUpRight, Search, Info, Link2, Copy } from "lucide-react";
import { credentialName, targets } from "./guide";
import type { Sheet, T, ExpiryItem, ExpiryState } from "./types";

export function ExpiryOverview({
  snap,
  t,
  open,
}: {
  snap: Sheet;
  t: T;
  open: (item: ExpiryItem) => void;
}) {
  const [filter, setFilter] = useState("attention");
  const [project, setProject] = useState("");
  const [env, setEnv] = useState("");
  const [horizon, setHorizon] = useState("");
  const [sort, setSort] = useState("priority");
  const [query, setQuery] = useState("");
  const [copyStatus, setCopyStatus] = useState("");
  useEffect(() => {
    setCopyStatus("");
  }, [filter, project, env, horizon, sort, query]);
  const labels: Record<ExpiryState, string> = {
    invalid: t("無効", "Invalid", "无效"),
    expired: t("期限切れ", "Expired", "已过期"),
    soon: t("30日以内", "Within 30 days", "30天内"),
    unchecked: t(
      "Apple API未照合",
      "Apple API unchecked",
      "尚未通过 Apple API 核对",
    ),
    unknown: t("期限未設定", "Expiry not set", "未设置到期日期"),
    valid: t("期限に余裕あり", "Not due soon", "未临近到期"),
  };
  const items = (snap.expiryOverview?.items ?? []).filter(
    (item) =>
      (!project ||
        String(item.source_id) === project ||
        item.projects.some((p) => String(p.id) === project)) &&
      (!env || item.scope.env === env) &&
      (!horizon ||
        (item.days !== null && item.days >= 0 && item.days <= Number(horizon))) &&
      [
        item.def.key,
        credentialName(item.def, t),
        item.source,
        ...item.projects.map((p) => p.name),
      ]
        .join(" ")
        .toLowerCase()
        .includes(query.trim().toLowerCase()),
  );
  const rows = items.filter(
    (item) =>
      filter === "all" ||
      (filter === "attention"
        ? item.state !== "valid"
        : item.flags.includes(filter as ExpiryState)),
  );
  if (sort === "expiry") {
    rows.sort((a, b) => {
      if (a.days === null) return b.days === null ? 0 : 1;
      if (b.days === null) return -1;
      return a.days - b.days;
    });
  }
  async function copyRenewalList() {
    const header = [
      t("項目", "Credential", "凭据"),
      t("共有元", "Source project", "来源项目"),
      t("環境", "Environment", "环境"),
      t("期限", "Expiry", "到期日期"),
      t("状態", "Status", "状态"),
      t("影響先", "Affected projects", "受影响的项目"),
    ];
    const records = rows.map((item) => [
      credentialName(item.def, t),
      item.source,
      item.scope.env,
      item.expires,
      item.flags.map((flag) => labels[flag]).join(", "),
      item.projects.map((project) => project.name).join(", "),
    ]);
    const text = [header, ...records]
      .map((record) =>
        record.map((value) => {
          const cell = value.replace(/[\t\r\n]/g, " ").trim();
          return /^[=+@-]/.test(cell) ? "'" + cell : cell;
        }).join("\t"),
      )
      .join("\n");
    try {
      await navigator.clipboard.writeText(text);
      setCopyStatus(t("コピーしました", "Copied", "已复制"));
    } catch {
      setCopyStatus(t("コピーできませんでした", "Copy failed", "复制失败"));
    }
  }
  return (
    <section className="expiry-overview">
      <div className="expiry-filters">
        <label className="input-icon">
          <Search size={15} />
          <input
            aria-label={t(
              "期限一覧を検索",
              "Search expiry overview",
              "搜索到期列表",
            )}
            placeholder={t(
              "項目・プロジェクトを検索",
              "Search credentials or projects",
              "搜索凭据或项目",
            )}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </label>
        <select
          aria-label={t(
            "プロジェクトで絞り込み",
            "Filter by project",
            "按项目筛选",
          )}
          value={project}
          onChange={(e) => setProject(e.target.value)}
        >
          <option value="">
            {t("すべてのプロジェクト", "All projects", "所有项目")}
          </option>
          {snap.projects.map((p) => (
            <option key={p.id} value={p.id}>
              {p.name}
            </option>
          ))}
        </select>
        <select
          aria-label={t(
            "環境で絞り込み",
            "Filter by environment",
            "按环境筛选",
          )}
          value={env}
          onChange={(e) => setEnv(e.target.value)}
        >
          <option value="">
            {t("すべての環境", "All environments", "所有环境")}
          </option>
          {["Development", "Staging", "Production"].map((value) => (
            <option key={value}>{value}</option>
          ))}
        </select>
        <select
          aria-label={t("更新計画の期間", "Renewal planning period", "续期计划时段")}
          value={horizon}
          onChange={(e) => {
            setHorizon(e.target.value);
            setFilter(e.target.value ? "all" : "attention");
            setCopyStatus("");
          }}
        >
          <option value="">{t("すべての期限", "Any expiry date", "所有到期日期")}</option>
          {[7, 30, 90].map((days) => (
            <option key={days} value={days}>
              {t(`${days}日以内に期限`, `Expires within ${days} days`, `${days}天内到期`)}
            </option>
          ))}
        </select>
        <select
          aria-label={t("並べ替え", "Sort expiry list", "排序")}
          value={sort}
          onChange={(e) => {
            setSort(e.target.value);
            setCopyStatus("");
          }}
        >
          <option value="priority">{t("確認優先順", "Review priority", "按检查优先级")}</option>
          <option value="expiry">{t("期限の早い順", "Earliest expiry first", "按到期日期升序")}</option>
        </select>
      </div>
      <div
        className="expiry-tabs"
        role="group"
        aria-label={t("確認する状態", "Status to review", "要查看的状态")}
      >
        {(
          [
            "attention",
            "all",
            "invalid",
            "expired",
            "soon",
            "unchecked",
            "unknown",
            "valid",
          ] as const
        ).map((value) => {
          const count = items.filter(
            (item) =>
              value === "all" ||
              (value === "attention"
                ? item.state !== "valid"
                : item.flags.includes(value)),
          ).length;
          return (
            <button
              key={value}
              aria-pressed={filter === value}
              onClick={() => setFilter(value)}
            >
              {value === "attention"
                ? t("要確認", "Needs review", "需要检查")
                : value === "all"
                  ? t("すべて", "All", "全部")
                  : labels[value]}{" "}
              <b>{count}</b>
            </button>
          );
        })}
      </div>
      <small className="expiry-context">
        {t("基準日", "As of", "基准日期")} · {snap.expiryOverview?.as_of || "—"}
        <span
          title={t(
            "証明書・キーストアと、期限を設定した項目を表示します。共有する値はまとめて表示し、開くと共有元を優先します。",
            "Shows certificates, keystores and credentials with an expiry. Shared values are grouped and open at their source when available.",
            "显示证书、密钥库和已设置到期日期的凭据。共享值合并显示，并优先打开来源项目。",
          )}
        >
          <Info size={13} />
        </span>
      </small>
      <div className="expiry-filters">
        <button type="button" disabled={!rows.length} onClick={copyRenewalList}>
          <Copy size={14} />
          {t("表示中の一覧をコピー", "Copy visible list", "复制当前列表")}
        </button>
        <small role="status">{copyStatus}</small>
      </div>
      <div className="expiry-list">
        {!rows.length && (
          <div className="empty">
            {t(
              "該当する項目はありません。",
              "No matching items.",
              "没有符合条件的项目。",
            )}
          </div>
        )}
        {rows.map((item) => (
          <button
            className="expiry-item"
            key={`${item.source_id}/${item.scope.env}/${item.def.key}`}
            onClick={() => open(item)}
          >
            <div className="expiry-title">
              <strong>{credentialName(item.def, t)}</strong>
              <span className={"badge expiry-" + item.state}>
                {labels[item.state]}
              </span>
              <ArrowUpRight size={14} />
            </div>
            <code>{item.def.key}</code>
            <div className="expiry-date">
              <b>{item.expires || labels.unknown}</b>
              {item.days !== null && (
                <span>
                  {item.days === 0
                    ? t("本日期限", "Due today", "今天到期")
                    : item.days < 0
                      ? t(
                          `期限から${-item.days}日`,
                          `${-item.days} days overdue`,
                          `已过期${-item.days}天`,
                        )
                      : t(
                          `あと${item.days}日`,
                          `${item.days} days left`,
                          `剩余${item.days}天`,
                        )}
                </span>
              )}
            </div>
            <small>
              {item.source} · {item.scope.env} · {targets[item.scope.target]}
            </small>
            {item.projects.length > 1 && (
              <small className="expiry-shared">
                <Link2 size={12} />
                {item.projects.map((p) => p.name).join(" · ")}
              </small>
            )}
            {item.flags.includes("unchecked") && item.state !== "unchecked" && (
              <small>{labels.unchecked}</small>
            )}
            {item.checked && (
              <small>
                {t("最終API照合", "Last API match", "上次 API 核对")} ·{" "}
                {new Date(item.checked).toLocaleString(
                  document.documentElement.lang,
                )}
              </small>
            )}
          </button>
        ))}
      </div>
    </section>
  );
}
