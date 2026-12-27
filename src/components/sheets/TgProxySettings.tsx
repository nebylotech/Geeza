import React, { useEffect, useState } from "react";
import { ArrowDownToLine, Loader2, RefreshCw, Send } from "lucide-react";
import { api } from "../../api";
import type { Dict } from "../../i18n";
import type { EngineUpdateInfo, RuntimeStatus, TgProxyOptions } from "../../types";
import { ToggleRow } from "../ui";
import { modeTheme } from "../modeTheme";
import type { AppMode } from "../../types";

const inputClass =
  "w-full rounded-[12px] bg-[#151518] border border-white/[0.08] px-3 py-2 text-[12px] text-white placeholder:text-white/30 outline-none focus:border-white/25 transition disabled:opacity-50";
const labelClass = "text-[11.5px] font-medium text-white/55 mb-1 block";
const hintClass = "text-[10.5px] text-white/30 mt-1 leading-snug";

export const TgProxySettings: React.FC<{
  t: Dict;
  mode: Exclude<AppMode, "switching">;
  onStatusChange: (s: RuntimeStatus) => void;
  onError: (error: unknown) => void;
}> = ({ t, mode, onStatusChange, onError }) => {
  const accent = modeTheme(mode);
  const [options, setOptions] = useState<TgProxyOptions | null>(null);
  const [engine, setEngine] = useState<EngineUpdateInfo | null>(null);
  const [saving, setSaving] = useState(false);
  const [engineBusy, setEngineBusy] = useState(false);
  const [saved, setSaved] = useState(false);

  const refreshEngine = async () => {
    try {
      const info = await api.checkEngineUpdates();
      setEngine(info.tgProxy);
    } catch {
      // Engine check is informational; settings remain usable offline.
    }
  };

  useEffect(() => {
    (async () => {
      try {
        setOptions(await api.getTgProxyOptions());
      } catch (e) {
        onError(e);
      }
      await refreshEngine();
    })();
  }, []);

  const patch = (next: Partial<TgProxyOptions>) => {
    setSaved(false);
    setOptions((prev) => (prev ? { ...prev, ...next } : prev));
  };

  const handleDownload = async () => {
    if (engineBusy) return;
    setEngineBusy(true);
    try {
      await api.downloadTgProxy();
      await refreshEngine();
      onStatusChange(await api.getStatus());
    } catch (e) {
      onError(e);
    } finally {
      setEngineBusy(false);
    }
  };

  const handleSave = async () => {
    if (!options || saving) return;
    setSaving(true);
    setSaved(false);
    try {
      await api.saveTgProxyOptions(options);
      setOptions(await api.getTgProxyOptions());
      onStatusChange(await api.getStatus());
      setSaved(true);
    } catch (e) {
      onError(e);
    } finally {
      setSaving(false);
    }
  };

  const handleRegenerate = async () => {
    if (saving) return;
    setSaving(true);
    setSaved(false);
    try {
      await api.regenerateTgProxySecret();
      setOptions(await api.getTgProxyOptions());
      onStatusChange(await api.getStatus());
      setSaved(true);
    } catch (e) {
      onError(e);
    } finally {
      setSaving(false);
    }
  };

  const installed = engine?.installed ?? false;
  const updateAvailable = engine?.updateAvailable ?? false;

  return (
    <div className="space-y-2">
      <div className="px-1 text-[11px] font-semibold uppercase tracking-[0.08em] text-white/35">
        {t.sectionTgProxy}
      </div>
      <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-4 space-y-4">
        <div className="flex items-center justify-between gap-3">
          <div className="flex items-center gap-2.5 min-w-0">
            <div className="w-8 h-8 rounded-full bg-[#2AABEE]/15 flex items-center justify-center shrink-0">
              <Send className="w-4 h-4 text-[#2AABEE]" />
            </div>
            <div className="min-w-0">
              <div className="text-[13.5px] font-semibold text-white/95 leading-snug">
                {t.tgProxyShortTitle}
              </div>
              <div className="text-[11.5px] text-white/45 leading-snug">
                {!installed
                  ? t.tgProxyNotInstalled
                  : engine?.installedVersion
                    ? t.tgProxyVersion.replace("{version}", `v${engine.installedVersion}`)
                    : t.tgProxyDesc}
              </div>
            </div>
          </div>
          <button
            type="button"
            onClick={() => void handleDownload()}
            disabled={engineBusy}
            className="px-3 py-1.5 rounded-full bg-white/[0.06] hover:bg-white/[0.11] border border-white/[0.08] text-[12px] font-medium text-white/85 transition cursor-pointer disabled:opacity-50 shrink-0 flex items-center gap-1.5"
          >
            {engineBusy ? (
              <Loader2 className="w-3.5 h-3.5 animate-spin" />
            ) : (
              <ArrowDownToLine className="w-3.5 h-3.5" />
            )}
            {engineBusy
              ? t.tgProxyUpdating
              : !installed
                ? t.tgProxyInstallBtn
                : updateAvailable
                  ? t.tgProxyUpdateBtn
                  : t.tgProxyUpToDate}
          </button>
        </div>

        {options && (
          <>
            <div className="text-[11.5px] text-white/40 leading-snug">{t.tgProxyDesc}</div>

            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className={labelClass}>{t.tgProxyPort}</label>
                <input
                  type="number"
                  min={1}
                  max={65535}
                  value={options.port}
                  disabled={saving}
                  onChange={(e) => patch({ port: Number(e.target.value) || 0 })}
                  className={inputClass}
                />
              </div>
              <div>
                <label className={labelClass}>{t.tgProxyPoolSize}</label>
                <input
                  type="number"
                  min={1}
                  max={64}
                  value={options.poolSize}
                  disabled={saving}
                  onChange={(e) => patch({ poolSize: Number(e.target.value) || 0 })}
                  className={inputClass}
                />
              </div>
              <div>
                <label className={labelClass}>{t.tgProxyHost}</label>
                <input
                  type="text"
                  value={options.host}
                  disabled={saving}
                  onChange={(e) => patch({ host: e.target.value })}
                  className={inputClass}
                />
              </div>
              <div>
                <label className={labelClass}>{t.tgProxyLinkIp}</label>
                <input
                  type="text"
                  value={options.linkIp}
                  disabled={saving}
                  onChange={(e) => patch({ linkIp: e.target.value })}
                  className={inputClass}
                />
              </div>
            </div>

            <div>
              <label className={labelClass}>{t.tgProxySecret}</label>
              <div className="flex items-center gap-2">
                <input
                  type="text"
                  value={options.secret}
                  disabled={saving}
                  onChange={(e) => patch({ secret: e.target.value })}
                  className={`${inputClass} font-mono`}
                />
                <button
                  type="button"
                  onClick={() => void handleRegenerate()}
                  disabled={saving}
                  title={t.tgProxyRegenerate}
                  className="w-9 h-9 rounded-[12px] bg-white/[0.08] hover:bg-white/[0.14] border border-white/[0.08] flex items-center justify-center text-white/85 hover:text-white transition cursor-pointer shrink-0 disabled:opacity-40"
                >
                  <RefreshCw className="w-4 h-4" />
                </button>
              </div>
              <div className={hintClass}>{t.tgProxySecretHint}</div>
            </div>

            <div className="space-y-3">
              <div>
                <label className={labelClass}>{t.tgProxyCfDomain}</label>
                <input
                  type="text"
                  value={options.cfDomain}
                  disabled={saving}
                  onChange={(e) => patch({ cfDomain: e.target.value })}
                  className={inputClass}
                />
              </div>
              <div>
                <label className={labelClass}>{t.tgProxyCfWorker}</label>
                <input
                  type="text"
                  value={options.cfWorkerDomain}
                  disabled={saving}
                  onChange={(e) => patch({ cfWorkerDomain: e.target.value })}
                  className={inputClass}
                />
              </div>
              <div>
                <label className={labelClass}>{t.tgProxyPinnedUpstream}</label>
                <input
                  type="text"
                  value={options.pinnedUpstream}
                  disabled={saving}
                  onChange={(e) => patch({ pinnedUpstream: e.target.value })}
                  className={`${inputClass} font-mono`}
                />
                <div className={hintClass}>{t.tgProxyPinnedUpstreamHint}</div>
              </div>
              <div>
                <label className={labelClass}>{t.tgProxyExtraArgs}</label>
                <input
                  type="text"
                  value={options.extraArgs}
                  disabled={saving}
                  onChange={(e) => patch({ extraArgs: e.target.value })}
                  className={`${inputClass} font-mono`}
                />
                <div className={hintClass}>{t.tgProxyExtraArgsHint}</div>
              </div>
            </div>

            <div className="rounded-[14px] bg-black/20 border border-white/[0.05] overflow-hidden">
              <ToggleRow
                accentClassName={accent.base}
                title={t.tgProxyDefaultDomains}
                description={t.tgProxyDefaultDomainsDesc}
                checked={options.defaultDomains}
                disabled={saving}
                onChange={(value) => patch({ defaultDomains: value })}
              />
              <ToggleRow
                accentClassName={accent.base}
                title={t.tgProxySocks}
                description={t.tgProxySocksDesc}
                checked={options.socksEnabled}
                disabled={saving}
                onChange={(value) => patch({ socksEnabled: value })}
              />
              {options.socksEnabled && (
                <div className="px-4 pb-3">
                  <label className={labelClass}>{t.tgProxySocksPort}</label>
                  <input
                    type="number"
                    min={1}
                    max={65535}
                    value={options.socksPort}
                    disabled={saving}
                    onChange={(e) => patch({ socksPort: Number(e.target.value) || 0 })}
                    className={inputClass}
                  />
                </div>
              )}
              <ToggleRow
                accentClassName={accent.base}
                title={t.tgProxyAutoUpdate}
                description={t.tgProxyAutoUpdateDesc}
                checked={options.autoUpdate}
                disabled={saving}
                onChange={(value) => patch({ autoUpdate: value })}
              />
            </div>

            <div className="flex items-center justify-end gap-3">
              {saved && <span className="text-[11.5px] text-[#30D158]">{t.tgProxySaved}</span>}
              <button
                type="button"
                onClick={() => void handleSave()}
                disabled={saving}
                className={`px-4 py-2 rounded-full text-[12px] font-semibold transition cursor-pointer disabled:opacity-50 ${accent.primary}`}
              >
                {saving ? <Loader2 className="w-3.5 h-3.5 animate-spin inline mr-1.5" /> : null}
                {t.tgProxySave}
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
};
