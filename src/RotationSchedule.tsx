import { useState } from "react";
import { ArrowUpRight, CalendarClock } from "lucide-react";
import { credentialName, targets } from "./guide";
import type { Scope, Sheet, T } from "./types";

export function RotationSchedule({ snap, t, open }: {
  snap: Sheet;
  t: T;
  open: (scope: Scope, field: string) => void;
}) {
  const [env, setEnv] = useState("");
  const [filter, setFilter] = useState("all");
  const [project, setProject] = useState("");
  const rows = (snap.rotationSchedule ?? []).filter((item) =>
    (!env || item.scope.env === env) &&
    (!project || item.source_id === Number(project) || item.projects.includes(Number(project))) &&
    (filter === "all" || (filter === "overdue" ? item.days < 0 : item.days >= 0 && item.days <= 30)),
  );
  return (
    <section className="expiry-overview" aria-label={t("更新予定", "Rotation schedule", "轮换计划")}>
      <div className="expiry-filters">
        <select aria-label={t("更新予定の環境", "Rotation environment", "轮换环境")}
          value={env} onChange={(event) => setEnv(event.target.value)}>
          <option value="">{t("すべての環境", "All environments", "所有环境")}</option>
          {["Production", "Staging", "Development"].map((value) => <option key={value}>{value}</option>)}
        </select>
        <select aria-label={t("更新予定のプロジェクト", "Rotation project", "轮换项目")}
          value={project} onChange={(event) => setProject(event.target.value)}>
          <option value="">{t("すべてのプロジェクト", "All projects", "所有项目")}</option>
          {snap.projects.map((value) => <option key={value.id} value={value.id}>{value.name}</option>)}
        </select>
        <select aria-label={t("更新予定の状態", "Rotation status", "轮换状态")}
          value={filter} onChange={(event) => setFilter(event.target.value)}>
          <option value="all">{t("すべての更新予定", "All scheduled rotations", "所有轮换计划")}</option>
          <option value="overdue">{t("予定日超過", "Overdue", "已超过计划日期")}</option>
          <option value="soon">{t("30日以内", "Within 30 days", "30 天内")}</option>
        </select>
      </div>
      <div className="expiry-list">
        {!rows.length && <p className="empty">{t("該当する更新予定はありません。", "No matching scheduled rotations.", "没有符合条件的轮换计划。")}</p>}
        {rows.map((item) => (
          <button className="expiry-item" type="button"
            key={JSON.stringify([item.source_id, item.scope.env, item.def.key])}
            onClick={() => open(item.scope, item.def.key)}>
            <span className="expiry-title">
              <CalendarClock size={14} />
              <strong>{credentialName(item.def, t)}</strong>
              {item.days < 0 && <span className="badge expiry-expired">{t("予定日超過", "Overdue", "已超过计划日期")}</span>}
              {item.days >= 0 && item.days <= 30 && <span className="badge expiry-soon">{t("30日以内", "Within 30 days", "30 天内")}</span>}
              <ArrowUpRight size={14} />
            </span>
            <span className="expiry-date">
              <b>{t("更新予定", "Rotation", "轮换")} · <time dateTime={item.next}>{item.next}</time></b>
              {item.expires && <span>{t("有効期限", "Expiry", "到期")} · <time dateTime={item.expires}>{item.expires}</time></span>}
            </span>
            <small>{item.source} · {item.scope.env} · {targets[item.scope.target]}</small>
          </button>
        ))}
      </div>
    </section>
  );
}
