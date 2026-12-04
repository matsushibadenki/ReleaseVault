import { ExternalLink } from "lucide-react";
import { credentialSet } from "./credentialSets";
import { targets, type Words } from "./guide";
import type { FormValues, Row, Sheet, T } from "./types";

const steps: Record<NonNullable<Row["recoveryGuide"]>, Words[]> = {
  "play-upload": [
    ["新しいアップロード鍵を作成し、公開証明書をPEM形式で書き出します。", "Create a new upload key and export its public certificate as PEM.", "创建新的上传密钥并将其公钥证书导出为 PEM。"],
    ["Play Consoleでアップロード鍵のリセットを申請し、新しい公開証明書を提出します。", "Request an upload key reset in Play Console and submit the new public certificate.", "在 Play Console 申请重置上传密钥并提交新公钥证书。"],
    ["承認後にVaultとCIの鍵・Alias・パスワードを更新し、テストトラックへのアップロードを確認します。", "After approval, update the key, alias and passwords in the vault and CI, then verify a test-track upload.", "批准后更新保险库和 CI 中的密钥、别名和密码，再验证测试轨道上传。"],
  ],
  "apple-api": [
    ["影響するジョブを確認します。漏洩時は公式手順に従って対象のキーを失効させます。", "Identify affected jobs. If the key is compromised, revoke it using Apple's instructions.", "确认受影响的作业。密钥泄露时按 Apple 的说明将其撤销。"],
    ["必要な権限で代替キーを発行し、.p8とKey IDをVault・CIで差し替え、Issuer IDを確認します。", "Issue a replacement with the required access, update its .p8 and Key ID in the vault and CI, and check the Issuer ID.", "以所需权限创建替代密钥，在保险库和 CI 中替换 .p8 和 Key ID，并确认 Issuer ID。"],
    ["利用するAPIまたは公証を確認し、通常の切り替えでは確認後に旧キーを失効させます。", "Verify the API calls or notarization you use. For a planned rotation, revoke the old key after verification.", "验证使用的 API 调用或公证。计划轮换时，在验证后撤销旧密钥。"],
  ],
  "apple-certificate": [
    ["証明書の種別と共有先を確認します。失効の手続きは種別ごとに公式ガイドで確認してください。", "Check the certificate type and where it is used. Follow Apple's revocation instructions for that certificate type.", "确认签名证书类型及其使用位置，并按该类型的官方说明执行撤销。"],
    ["代替証明書を発行し、必要に応じてプロファイルを再作成します。VaultとCIの署名情報を差し替えます。", "Issue a replacement, regenerate profiles as needed, and update signing credentials in the vault and CI.", "签发替代证书，按需重新生成描述文件，并更新保险库及 CI 的签名凭据。"],
    ["署名・プロファイルと、対象の配布先で必要な公証またはアップロードを確認します。", "Verify signing, the profile, and any notarization or upload required by the distribution target.", "验证签名、描述文件及分发渠道所需的公证或上传。"],
  ],
};

export function RotationPlanFields({ row, snap, t, busy, action }: {
  row: Row;
  snap: Sheet;
  t: T;
  busy: boolean;
  action: (op: string, data: FormValues) => void;
}) {
  const plan = row.rotation;
  const linked = Boolean(row.owner);
  const guide = row.recoveryGuide;
  const related = credentialSet(row.def)?.keys ?? [row.def.key];
  const fields = snap.rows.filter((item) => related.includes(item.def.key));
  const projects = new Set([snap.scope.project, row.owner, ...fields.flatMap((item) => item.dependents)]);
  const destinations = fields.flatMap((item) => {
    const mapping = item.actionsMapping ?? item.binding;
    return mapping ? [`${mapping.repo} · ${mapping.environment || "Repository"} · ${mapping.name || item.def.key}`] : [];
  });
  const dates = [
    ["next", t("次回更新予定日", "Next rotation", "下次轮换日期")],
    ["rotated", t("最終更新日", "Last rotated", "上次轮换日期")],
    ["reviewed", t("最終確認日", "Last reviewed", "上次确认日期")],
  ] as const;
  return (
    <>
      {linked && <small>{t("共有元で更新計画を編集してください。", "Edit the rotation plan in its source project.", "请在来源项目中编辑轮换计划。")}</small>}
      <div className="rotation-dates">
        {dates.map(([key, label]) => (
          <label key={key}>
            {label}
            {linked
              ? <span>{plan?.[key] || "—"}</span>
              : <input type="date" name={`rotation_${key}`} defaultValue={plan?.[key] ?? ""} />}
          </label>
        ))}
        <label>
          {t("担当者・チーム", "Owner or team", "负责人或团队")}
          {linked ? <span>{plan?.contact || "—"}</span>
            : <input name="rotation_contact" maxLength={120} defaultValue={plan?.contact ?? ""} />}
        </label>
      </div>
      {guide && (
        <details className="rotation-recovery">
          <summary>{t("失効・紛失時の復旧手順", "Revocation and recovery", "撤销和恢复步骤")}</summary>
          <small>{t("影響先", "Affected targets", "受影响的渠道")} · {snap.scope.env}</small>
          <ul>
            {snap.projects.filter((project) => projects.has(project.id)).map((project) => (
              <li key={project.id}>
                {project.name} · {project.targets.filter((id) =>
                  fields.some((item) => item.def.targets.includes(id))
                ).map((id) => targets[id]).join(" / ")}
              </li>
            ))}
          </ul>
          {!!destinations.length && (
            <>
              <small>{t("現在のプロジェクトのCI再登録先", "CI destinations in this project", "当前项目的 CI 重新注册目标")}</small>
              <ul>{[...new Set(destinations)].map((destination) => <li key={destination}><code>{destination}</code></li>)}</ul>
            </>
          )}
          <ol>{steps[guide].map((step) => <li key={step[1]}>{t(...step)}</li>)}</ol>
          <div className="btnrow">
            <button type="button" disabled={busy} onClick={() => action("recovery-docs", {})}>
              <ExternalLink size={14} />{t("公式ガイド", "Official guide", "官方指南")}
            </button>
            <button type="button" disabled={busy} onClick={() => action("recovery-portal", {})}>
              <ExternalLink size={14} />{t("管理ページ", "Management portal", "管理页面")}
            </button>
          </div>
        </details>
      )}
    </>
  );
}
