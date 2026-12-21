import React, { useEffect, useState } from "react";
import {
  ChevronDown,
  FileText,
  Gamepad2,
  PlayCircle,
  Save,
  Shield,
} from "lucide-react";
import { api } from "../../api";
import { type Dict } from "../../i18n";
import type { ZapretOptions } from "../../types";
import { modeTheme, type StableMode } from "../modeTheme";
import { FullPageFrame } from "../FullPageFrame";
import { SegmentedControl } from "../SegmentedControl";

export const ZapretOptionsSheet: React.FC<{
  t: Dict;
  mode: StableMode;
  onError: (error: unknown) => void;
  onClose: () => void;
}> = ({ t, mode, onError, onClose }) => {
  const accent = modeTheme(mode);
  const [opts, setOpts] = useState<ZapretOptions | null>(null);
  const [listFile, setListFile] = useState("list-general-user.txt");
  const [listText, setListText] = useState("");
  const [showLists, setShowLists] = useState(false);

  const listFiles = [
    { file: "list-general-user.txt", label: t.listGeneralUser },
    { file: "list-exclude-user.txt", label: t.listExcludeUser },
    { file: "ipset-exclude-user.txt", label: t.listIpExcludeUser },
    { file: "list-general.txt", label: t.listGeneral },
    { file: "list-exclude.txt", label: t.listExclude },
  ];

  const gameModes = [
    { id: "disabled", label: t.modeDisabled },
    { id: "all", label: "TCP + UDP" },
    { id: "tcp", label: "TCP" },
    { id: "udp", label: "UDP" },
  ];

  const ytModes = [
    { id: "disabled", label: t.modeDisabled },
    { id: "ws-disorder", label: t.ytStandard },
    { id: "ws-disorder2", label: t.ytEnhanced },
    { id: "ws-fake", label: t.ytFake },
  ];

  const ipsetModes = [
    { id: "loaded", label: t.ipsetLoaded, hint: t.ipsetLoadedHint },
    { id: "any", label: t.ipsetAny, hint: t.ipsetAnyHint },
    { id: "none", label: t.modeDisabled, hint: t.ipsetNoneHint },
  ];

  useEffect(() => {
    api
      .getZapretOptions()
      .then(setOpts)
      .catch((e) => onError(e));
  }, []);

  useEffect(() => {
    if (!showLists) return;
    api
      .readZapretList(listFile)
      .then(setListText)
      .catch((e) => onError(e));
  }, [listFile, showLists]);

  const updateOpt = async (patch: Partial<ZapretOptions>) => {
    if (!opts) return;
    const next = { ...opts, ...patch };
    setOpts(next);
    try {
      const savedOpts = await api.saveZapretOptions(next);
      setOpts(savedOpts);
    } catch (e) {
      onError(e);
    }
  };

  const setIpset = async (mode: string) => {
    try {
      const st = await api.setZapretIpsetMode(mode);
      if (opts) setOpts({ ...opts, ipsetStatus: st });
    } catch (e) {
      onError(e);
    }
  };

  const saveList = async () => {
    try {
      await api.saveZapretList(listFile, listText);
    } catch (e) {
      onError(e);
    }
  };

  return (
    <FullPageFrame
      t={t}
      title={t.optionsTitle}
      glowColor={accent.glow}
      subtitle={t.optionsSubtitle}
      onClose={onClose}
    >
      <div className="space-y-4">

        <div className="flex items-center justify-between px-1">
          <span className="text-[11px] font-semibold uppercase tracking-[0.08em] text-white/35">
            {t.optionsParams}
          </span>
        </div>

        {opts && (
          <div className="space-y-3">

            <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-4 space-y-3">
              <div className="flex items-start gap-2.5">
                <Gamepad2 className={`w-4 h-4 ${accent.icon} shrink-0 mt-0.5`} />
                <div>
                  <div className="text-[14px] font-medium text-white/95 leading-snug">
                    {t.optsGameFilter}
                  </div>
                  <div className="text-[12px] text-white/45 mt-0.5 leading-snug">
                    {t.optsGameFilterDesc}
                  </div>
                </div>
              </div>
              <SegmentedControl
                value={opts.gameFilterMode}
                onChange={(mode) => updateOpt({ gameFilterMode: mode })}
                ariaLabel={t.optsGameFilterAria}
                containerClassName="rounded-full bg-black/45 border border-white/[0.05]"
                paddingClassName="p-1"
                thumbClassName={accent.thumb}
                options={gameModes.map((m) => ({ value: m.id, label: m.label }))}
                itemClassName="py-1.5 rounded-full text-[12px] font-medium duration-300"
                activeItemClassName={accent.text}
                inactiveItemClassName="text-white/55 hover:text-white/90"
              />
            </div>

            <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-4 space-y-3">
              <div className="flex items-start gap-2.5">
                <PlayCircle className={`w-4 h-4 ${accent.icon} shrink-0 mt-0.5`} />
                <div>
                  <div className="text-[14px] font-medium text-white/95 leading-snug">
                    {t.optsYoutube}
                  </div>
                  <div className="text-[12px] text-white/45 mt-0.5 leading-snug">
                    {t.optsYoutubeDesc}
                  </div>
                </div>
              </div>
              <SegmentedControl
                value={opts.youtubeWsMode}
                onChange={(mode) => updateOpt({ youtubeWsMode: mode })}
                ariaLabel={t.optsYoutubeAria}
                containerClassName="rounded-full bg-black/45 border border-white/[0.05]"
                paddingClassName="p-1"
                thumbClassName={accent.thumb}
                options={ytModes.map((m) => ({ value: m.id, label: m.label }))}
                itemClassName="py-1.5 rounded-full text-[12px] font-medium duration-300"
                activeItemClassName={accent.text}
                inactiveItemClassName="text-white/55 hover:text-white/90"
              />
            </div>

            <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-4 space-y-3">
              <div className="flex items-start gap-2.5">
                <Shield className={`w-4 h-4 ${accent.icon} shrink-0 mt-0.5`} />
                <div>
                  <div className="text-[14px] font-medium text-white/95 leading-snug">
                    {t.optsIpset}
                  </div>
                  <div className="text-[12px] text-white/45 mt-0.5 leading-snug">
                    {t.optsIpsetDesc}
                  </div>
                </div>
              </div>
              <div className="grid grid-cols-3 gap-2">
                {ipsetModes.map((m) => {
                  const active = opts.ipsetStatus === m.id;
                  return (
                    <button
                      key={m.id}
                      onClick={() => setIpset(m.id)}
                      className={`px-2.5 py-2 rounded-2xl border text-left transition-colors duration-300 cursor-pointer ${
                        active
                          ? accent.selected
                          : "bg-black/35 border-white/[0.06] text-white/60 hover:text-white/90 hover:bg-white/[0.04]"
                      }`}
                    >
                      <div className="text-[13px] font-semibold leading-tight">{m.label}</div>
                      <div className="text-[11px] text-white/40 mt-0.5 leading-tight">
                        {m.hint}
                      </div>
                    </button>
                  );
                })}
              </div>
            </div>
          </div>
        )}

        <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] overflow-hidden">
          <button
            type="button"
            onClick={() => setShowLists((v) => !v)}
            className="w-full px-4 py-3.5 flex items-center justify-between text-left hover:bg-white/[0.025] transition cursor-pointer"
          >
            <div className="flex items-center gap-2.5">
              <FileText className="w-4 h-4 text-white/50" />
              <div>
                <div className="text-[14px] font-medium text-white/90">
                  {t.optsLists}
                </div>
                <div className="text-[12px] text-white/40">
                  {t.optsListsDesc}
                </div>
              </div>
            </div>
            <ChevronDown
              className={`w-4 h-4 text-white/45 motion-twist ${showLists ? "rotate-180" : "rotate-0"}`}
            />
          </button>

          <div
            className={`grid motion-collapse ${
              showLists ? "grid-rows-[1fr] opacity-100" : "grid-rows-[0fr] opacity-0"
            }`}
          >
            <div className="overflow-hidden">
              <div className="px-4 pb-4 pt-1 space-y-2.5">
                <div className="flex items-center gap-2 pt-2">
                  <select
                    value={listFile}
                    onChange={(e) => setListFile(e.target.value)}
                    className={`flex-1 rounded-full bg-black/45 border border-white/[0.08] px-3.5 py-2 text-[13px] text-white focus:outline-none ${accent.focus}`}
                  >
                    {listFiles.map((l) => (
                      <option key={l.file} value={l.file}>
                        {l.label}
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={saveList}
                    className={`flex items-center gap-1.5 px-3.5 py-2 rounded-full ${accent.primary} text-[13px] font-semibold transition cursor-pointer shrink-0`}
                  >
                    <Save className="w-3.5 h-3.5" />
                    {t.optsSave}
                  </button>
                </div>
                <textarea
                  value={listText}
                  onChange={(e) => setListText(e.target.value)}
                  rows={6}
                  className={`w-full resize-none rounded-2xl bg-black/50 border border-white/[0.08] p-3 text-[12px] font-mono text-white/85 focus:outline-none ${accent.focus}`}
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </FullPageFrame>
  );
};
