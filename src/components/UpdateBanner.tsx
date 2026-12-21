import React from "react";
import { ArrowDownToLine, Loader2, X } from "lucide-react";
import type { Dict } from "../i18n";
import type { AppUpdateInfo, AppUpdateProgress } from "../types";

interface UpdateBannerProps {
  t: Dict;
  update: AppUpdateInfo;
  progress: AppUpdateProgress | null;
  installing: boolean;
  error: string | null;
  accentClassName: string;
  onInstall: () => void;
  onOpenDetails?: () => void;
  onDismiss: () => void;
}

export const UpdateBanner: React.FC<UpdateBannerProps> = ({
  t,
  update,
  progress,
  installing,
  error,
  accentClassName,
  onInstall,
  onOpenDetails,
  onDismiss,
}) => {
  const versionLabel = update.latestVersion ? `v${update.latestVersion}` : "";
  const isDownloading = installing && progress?.stage === "downloading";
  const isFinalizing = installing && progress?.stage === "installing";
  const percent = progress?.percent ?? 0;

  return (
    <div className="mb-3 rounded-[16px] bg-[#0A84FF]/12 border border-[#0A84FF]/30 px-3.5 py-2.5 motion-colors">
      <div className="flex items-center justify-between gap-2.5">
        <div
          onClick={onOpenDetails}
          className={`flex items-center gap-2.5 min-w-0 flex-1 ${onOpenDetails ? "cursor-pointer" : ""}`}
        >
          <div className="w-7 h-7 rounded-full bg-[#0A84FF]/20 flex items-center justify-center shrink-0">
            {installing ? (
              <Loader2 className="w-3.5 h-3.5 text-[#0A84FF] animate-spin" />
            ) : (
              <ArrowDownToLine className="w-3.5 h-3.5 text-[#0A84FF]" />
            )}
          </div>
          <div className="min-w-0">
            <div className="text-[12.5px] font-semibold text-white truncate">
              {isFinalizing
                ? t.updateInstalling
                : isDownloading
                  ? t.updateDownloading.replace("{percent}", String(percent))
                  : t.updateAvailableTitle.replace("{version}", versionLabel)}
            </div>
            <div className="text-[11px] text-white/55 truncate">
              {error ? error : t.updateAvailableSubtitle}
            </div>
          </div>
        </div>

        <div className="flex items-center gap-1.5 shrink-0">
          {!installing && update.downloadUrl && (
            <button
              type="button"
              onClick={onInstall}
              className={`px-3 py-1.5 rounded-full text-[11.5px] font-semibold transition cursor-pointer ${accentClassName}`}
            >
              {t.updateInstall}
            </button>
          )}
          {!installing && (
            <button
              type="button"
              onClick={onDismiss}
              aria-label={t.close}
              className="w-6 h-6 rounded-full flex items-center justify-center text-white/45 hover:text-white hover:bg-white/[0.08] transition cursor-pointer"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          )}
        </div>
      </div>

      {isDownloading && (
        <div className="mt-2 h-1 w-full rounded-full bg-white/[0.10] overflow-hidden">
          <div
            className="h-full rounded-full bg-[#0A84FF] transition-all duration-200"
            style={{ width: `${Math.max(4, percent)}%` }}
          />
        </div>
      )}
    </div>
  );
};
