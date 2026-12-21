import React from "react";
import { ExternalLink, Send } from "lucide-react";
import type { Dict } from "../i18n";
import type { TgProxyStatus } from "../types";

interface TgProxyCardProps {
  t: Dict;
  status: TgProxyStatus;
  busy: boolean;
  onToggle: () => void;
  onConnect: () => void;
}

export const TgProxyCard: React.FC<TgProxyCardProps> = React.memo(
  ({ t, status, busy, onToggle, onConnect }) => (
    <section className="rounded-[22px] bg-[#141417] border border-white/[0.06] px-4 py-2.5 flex items-center justify-between gap-2.5 shrink-0">
      <div className="flex items-center gap-2.5 min-w-0">
        <div
          className={`w-7 h-7 rounded-full flex items-center justify-center shrink-0 transition-colors duration-300 ${
            status.running ? "bg-[#2AABEE]/20 text-[#2AABEE]" : "bg-white/[0.05] text-white/45"
          }`}
        >
          <Send className="w-3.5 h-3.5 -translate-x-[0.5px] translate-y-[0.5px]" />
        </div>
        <span className="text-[14px] font-semibold text-white/95 truncate">
          {t.tgProxyShortTitle}
        </span>
        {status.running && (
          <span className="text-[11px] px-2 py-0.5 rounded-full bg-[#2AABEE]/12 text-[#5fc0f5] font-mono shrink-0">
            :{status.port}
          </span>
        )}
      </div>

      <div className="flex items-center gap-2 shrink-0">
        {status.running && (
          <button
            type="button"
            onClick={onConnect}
            title={t.tgProxyConnectBtn}
            className="flex items-center gap-1 px-2.5 py-1 rounded-full bg-white/[0.05] hover:bg-white/[0.1] border border-white/[0.05] text-[12px] font-medium text-white/85 transition cursor-pointer"
          >
            <ExternalLink className="w-3 h-3 text-[#2AABEE]" />
            <span>{t.tgProxyConnectShort}</span>
          </button>
        )}

        <button
          type="button"
          role="switch"
          aria-checked={status.running}
          aria-label={t.tgProxyShortTitle}
          disabled={busy}
          onClick={onToggle}
          className={`relative w-10 h-6 rounded-full transition-colors duration-250 cursor-pointer disabled:opacity-50 shrink-0 ${
            status.running ? "bg-[#2AABEE]" : "bg-white/[0.12] hover:bg-white/[0.18]"
          }`}
        >
          <span
            className={`block w-4.5 h-4.5 rounded-full bg-white shadow-sm transition-transform duration-250 ease-out ${
              status.running ? "translate-x-[19px]" : "translate-x-[3px]"
            }`}
          />
        </button>
      </div>
    </section>
  )
);
