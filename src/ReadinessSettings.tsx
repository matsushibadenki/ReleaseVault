import { useState } from "react";
import { RotateCcw } from "lucide-react";
import { credentialName, targets } from "./guide";
import type { Sheet, T } from "./types";

export function ReadinessSettings({ snap, t, busy }: { snap: Sheet; t: T; busy: boolean }) {
  const project = snap.projects.find((item) => item.id === snap.scope.project);
  const target = snap.scope.target;
  const [reset, setReset] = useState(0);
  const policy = reset ? undefined : project?.readiness?.[target];
  const auto = t("自動判定", "Auto detect", "自动判断");
  const external = t("Vault外で管理／使用しない", "Managed elsewhere / not used", "在其他位置管理／不使用");
  const switchOptions = (
    <>
      <option value="auto">{auto}</option>
      <option value="enabled">{t("使用する", "Enabled", "使用")}</option>
      <option value="disabled">{t("使用しない", "Disabled", "不使用")}</option>
    </>
  );
  const showUpdater = ["mac-direct", "windows-direct", "windows-exe", "linux-appimage"].includes(target);
  const showGpg = ["linux-appimage", "linux-deb", "linux-rpm"].includes(target);

  return (
    <>
      <strong>{project?.name} · {targets[target] ?? target}</strong>
      <small>{t(
        "この配布先の全環境に適用されます。資格情報やワークフローの設定は各画面で管理します。",
        "Applies to all environments for this target. Manage credentials and workflows in their respective screens.",
        "应用于此渠道的所有环境。凭据和工作流在各自的界面管理。",
      )}</small>
      <div className="readiness-policy" key={reset}>
        {target === "mac-direct" && (
          <>
            <label>
              {t("macOSの署名方式", "macOS signing method", "macOS 签名方式")}
              <select name="readiness_mac_signing" defaultValue={policy?.mac_signing ?? "auto"}>
                <option value="auto">{auto}</option>
                <option value="certificate">Developer ID Application (.p12)</option>
                <option value="identity">{t("ローカルの署名ID", "Local signing identity", "本地签名身份")}</option>
                <option value="external">{external}</option>
              </select>
            </label>
            <label>
              {t("公証の認証方式", "Notarization authentication", "公证认证方式")}
              <select name="readiness_notarization" defaultValue={policy?.notarization ?? "auto"}>
                <option value="auto">{auto}</option>
                <option value="account">{t("Apple Accountのアプリ用パスワード", "Apple Account app-specific password", "Apple 账户 App 专用密码")}</option>
                <option value="api">App Store Connect API</option>
                <option value="external">{external}</option>
              </select>
            </label>
          </>
        )}
        {["windows-direct", "windows-exe"].includes(target) && (
          <label>
            {t("Windowsの署名方式", "Windows signing method", "Windows 签名方式")}
            <select name="readiness_windows_signing" defaultValue={policy?.windows_signing ?? "auto"}>
              <option value="auto">{auto}</option>
              <option value="pfx">PFX</option>
              <option value="azure">Azure</option>
              <option value="identity">{t("ローカルの署名ID", "Local signing identity", "本地签名身份")}</option>
              <option value="external">{external}</option>
            </select>
          </label>
        )}
        {showUpdater && (
          <label>
            {t("自動更新", "Updater", "自动更新")}
            <select name="readiness_updater" defaultValue={policy?.updater ?? "auto"}>{switchOptions}</select>
          </label>
        )}
        {showGpg && (
          <label>
            {t("GPG署名", "GPG signing", "GPG 签名")}
            <select name="readiness_gpg" defaultValue={policy?.gpg ?? "auto"}>{switchOptions}</select>
          </label>
        )}
        <fieldset>
          <legend>{t("項目ごとの設定", "Item requirements", "逐项要求")}</legend>
          <div className="readiness-policy-items">
            {snap.rows.map(({ def }) => (
              <label key={def.key}>
                <span>{credentialName(def, t)}<br /><code>{def.key}</code></span>
                <select name={`readiness_item_${def.key}`} defaultValue={
                  policy?.required.includes(def.key) ? "required"
                    : policy?.optional.includes(def.key) ? "optional" : "auto"
                }>
                  <option value="auto">{t("既定", "Default", "默认")}</option>
                  <option value="required">{t("必須", "Required", "必填")}</option>
                  <option value="optional">{t("任意", "Optional", "可选")}</option>
                </select>
              </label>
            ))}
          </div>
        </fieldset>
      </div>
      <button type="button" disabled={busy} onClick={() => setReset((count) => count + 1)}>
        <RotateCcw size={14} />{t("既定値に戻す", "Restore defaults", "恢复默认值")}
      </button>
    </>
  );
}
