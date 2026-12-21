import React, { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  AlertTriangle,
  ArrowRight,
  Check,
  Cpu,
  Download,
  Flame,
  Loader2,
  RefreshCw,
  Rocket,
  Server,
  ShieldAlert,
  ShieldCheck,
} from "lucide-react";
import { api } from "../../api";
import { fmt, translateError, translateMessage, type Dict, type Lang } from "../../i18n";
import { useEscapeKey } from "../../hooks/useEscapeKey";
import type {
  AppConfig,
  AppMessage,
  EngineUpdates,
  RuntimeStatus,
  StrategyTestProgress,
} from "../../types";
import { AppHeader } from "../AppHeader";
import { CountryFlag } from "../CountryFlag";
import { GeezaLogo } from "../GeezaLogo";
import { ToggleRow } from "../ui";

type Step = "welcome" | "engines" | "test" | "vpn" | "finish";
type EnginePhase = "idle" | "checking" | "downloading" | "ready" | "error";

const STEPS: Step[] = ["welcome", "engines", "test", "vpn", "finish"];

const STEP_GLOWS: Record<Step, string> = {
  welcome: "radial-gradient(680px circle at 50% -10%, rgba(10,132,255,0.18), transparent 64%)",
  engines: "radial-gradient(680px circle at 50% -10%, rgba(10,132,255,0.18), transparent 64%)",
  test: "radial-gradient(680px circle at 50% -10%, rgba(10,132,255,0.18), transparent 64%)",
  vpn: "radial-gradient(680px circle at 50% -10%, rgba(10,132,255,0.2), transparent 64%)",
  finish: "radial-gradient(680px circle at 50% -10%, rgba(10,132,255,0.18), transparent 64%)",
};

interface OnboardingWizardProps {
  t: Dict;
  onLangChange: (lang: Lang) => void;
  status: RuntimeStatus;
  config: AppConfig;
  testProgress: StrategyTestProgress | null;
  allowClose: boolean;
  onClose: () => void;
  onRefresh: () => Promise<void>;
  onRefreshStatus: () => Promise<void>;
  onApplyStrategy: (fileName: string) => Promise<void>;
  onImport: (text: string) => Promise<string | null>;
  onDownloadSingBox: () => Promise<string | null>;
  onFinish: (launchZapret: boolean) => Promise<void>;
}

export const OnboardingWizard: React.FC<OnboardingWizardProps> = ({
  t,
  onLangChange,
  status,
  config,
  testProgress,
  allowClose,
  onClose,
  onRefresh,
  onRefreshStatus,
  onApplyStrategy,
  onImport,
  onDownloadSingBox,
  onFinish,
}) => {
  useEscapeKey(() => {
    if (allowClose) onClose();
  });

  const [step, setStep] = useState<Step>("welcome");
  const [displayStep, setDisplayStep] = useState<Step>("welcome");
  const [stepTransitioning, setStepTransitioning] = useState(false);
  const [langPicked, setLangPicked] = useState(false);
  const [skippedTest, setSkippedTest] = useState(false);

  useEffect(() => {
    if (step === displayStep) return;
    setStepTransitioning(true);
    const id = window.setTimeout(() => {
      setDisplayStep(step);
      setStepTransitioning(false);
    }, 400);
    return () => window.clearTimeout(id);
  }, [step, displayStep]);

  const [zapretPhase, setZapretPhase] = useState<EnginePhase>("idle");
  const [singBoxPhase, setSingBoxPhase] = useState<EnginePhase>("idle");
  const [zapretVersion, setZapretVersion] = useState<string | null>(null);
  const [singBoxVersion, setSingBoxVersion] = useState<string | null>(null);
  const [zapretLatest, setZapretLatest] = useState<string | null>(null);
  const [singBoxLatest, setSingBoxLatest] = useState<string | null>(null);
  const prepareStartedRef = useRef(false);

  const [testError, setTestError] = useState(false);
  const testStartRef = useRef(false);
  const autoAppliedRef = useRef(false);

  const [vpnInput, setVpnInput] = useState("");
  const [vpnImporting, setVpnImporting] = useState(false);
  const [vpnImported, setVpnImported] = useState(false);
  const [vpnError, setVpnError] = useState<string | null>(null);
  const [singBoxBusy, setSingBoxBusy] = useState(false);

  const [launchZapret, setLaunchZapret] = useState(true);
  const [finishing, setFinishing] = useState(false);

  const runZapretDownload = async () => {
    setZapretPhase("downloading");
    try {
      const tag = await api.downloadZapret();
      setZapretVersion(tag);
      setZapretPhase("ready");
      await onRefresh();
    } catch (e) {
      console.error(translateError(t, e));
      setZapretPhase("error");
    }
  };

  const runSingBoxDownload = async () => {
    setSingBoxPhase("downloading");
    try {
      const tag = await onDownloadSingBox();
      if (tag) {
        setSingBoxVersion(tag);
        setSingBoxPhase("ready");
      } else {
        setSingBoxPhase("error");
      }
    } catch (e) {
      console.error(translateError(t, e));
      setSingBoxPhase("error");
    }
  };

  useEffect(() => {
    if (step !== "engines" || prepareStartedRef.current) return;
    prepareStartedRef.current = true;

    (async () => {
      setZapretPhase("checking");
      setSingBoxPhase("checking");

      let info: EngineUpdates | null = null;
      try {
        info = await api.checkEngineUpdates();
      } catch (e) {
        console.error(translateError(t, e));
      }

      const zInfo = info?.zapret;
      const sInfo = info?.singBox;
      if (zInfo?.latestVersion) setZapretLatest(zInfo.latestVersion);
      if (sInfo?.latestVersion) setSingBoxLatest(sInfo.latestVersion);
      if (zInfo?.installedVersion) setZapretVersion(zInfo.installedVersion);
      if (sInfo?.installedVersion) setSingBoxVersion(sInfo.installedVersion);

      const zapretReady = zInfo
        ? zInfo.installed && !zInfo.updateAvailable
        : status.zapretDirValid;
      const singBoxReady = sInfo
        ? sInfo.installed && !sInfo.updateAvailable
        : status.singBoxInstalled;

      if (zapretReady) {
        setZapretPhase("ready");
      } else {
        void runZapretDownload();
      }

      if (singBoxReady) {
        setSingBoxPhase("ready");
      } else {
        void runSingBoxDownload();
      }
    })();

  }, [step]);

  useEffect(() => {
    const un = listen<AppMessage>("strategy-test-error", (ev) => {
      console.error(translateMessage(t, ev.payload));
      setTestError(true);
      testStartRef.current = false;
    });
    return () => {
      un.then((f) => f()).catch(() => {});
    };
  }, [t]);

  const startTest = async () => {
    setTestError(false);
    autoAppliedRef.current = false;
    testStartRef.current = true;
    try {
      await api.startStrategyTest("dpi", []);
      await onRefreshStatus();
    } catch (e) {
      console.error(translateError(t, e));
      setTestError(true);
      testStartRef.current = false;
    }
  };

  useEffect(() => {
    if (step !== "test") return;
    if (!status.zapretDirValid) {
      setStep("vpn");
      return;
    }
    if (!status.isAdmin) return;
    if (testStartRef.current) return;
    if (testProgress?.running) return;
    if (testProgress?.finished && testProgress.testType === "dpi") return;
    void startTest();

  }, [step]);

  const testDone = Boolean(
    !testError &&
      testProgress?.finished &&
      testProgress.testType === "dpi" &&
      !testProgress.running
  );
  const isTesting = Boolean(
    !testError &&
      (status.testRunning ||
        (testProgress?.running && !testProgress?.finished && testProgress.testType === "dpi"))
  );

  useEffect(() => {
    if (
      step === "test" &&
      testDone &&
      !testProgress?.cancelled &&
      testProgress?.bestStrategy &&
      !autoAppliedRef.current
    ) {
      autoAppliedRef.current = true;
      void onApplyStrategy(testProgress.bestStrategy).catch((e) =>
        console.error(translateError(t, e))
      );
    }

  }, [step, testDone, testProgress?.cancelled, testProgress?.bestStrategy]);

  const percent =
    testProgress && testProgress.totalCount > 0
      ? Math.min(100, Math.round((testProgress.currentIndex / testProgress.totalCount) * 100))
      : 0;

  const cancelAndSkipTest = async () => {
    if (isTesting || testProgress?.running) {
      try {
        await api.cancelStrategyTest();
      } catch (e) {
        console.error(translateError(t, e));
      }
    }
    setSkippedTest(true);
    setStep("vpn");
  };

  const handleImportVpn = async () => {
    const text = vpnInput.trim();
    if (!text || vpnImporting) return;
    setVpnImporting(true);
    setVpnError(null);
    setVpnImported(false);
    const err = await onImport(text);
    setVpnImporting(false);
    if (err === null) {
      setVpnInput("");
      setVpnImported(true);
    } else {
      setVpnError(err);
    }
  };

  const handleDownloadSingBox = async () => {
    if (singBoxBusy) return;
    setSingBoxBusy(true);
    try {
      const tag = await onDownloadSingBox();
      if (tag) setSingBoxVersion(tag);
    } finally {
      setSingBoxBusy(false);
    }
  };

  const finish = async (launch: boolean) => {
    if (finishing) return;
    setFinishing(true);
    try {
      await onFinish(launch);
    } finally {
      setFinishing(false);
    }
  };

  const zapretUsable =
    zapretPhase === "ready" || (status.zapretDirValid && zapretPhase !== "downloading");
  const enginesBusy =
    zapretPhase === "checking" ||
    zapretPhase === "downloading" ||
    zapretPhase === "idle" ||
    singBoxPhase === "checking" ||
    singBoxPhase === "downloading" ||
    singBoxPhase === "idle";

  const selectedStrategy = config.selectedStrategy;
  const canLaunch =
    status.zapretDirValid && Boolean(selectedStrategy) && status.isAdmin;

  const goBack = () => {
    if (step === "engines") setStep("welcome");
    else if (step === "test") {
      if (!isTesting) setStep("engines");
    } else if (step === "vpn") {
      setStep(status.zapretDirValid && !skippedTest ? "test" : "engines");
    } else if (step === "finish") setStep("vpn");
  };

  return (
    <div className="h-screen w-screen flex flex-col bg-[#0e0e10] text-[#f5f5f7] overflow-hidden border border-white/[0.07] relative">
      {STEPS.map((s) => (
        <div
          key={s}
          aria-hidden="true"
          className={`pointer-events-none absolute inset-0 transition-opacity duration-[1200ms] ease-[cubic-bezier(0.16,1,0.3,1)] ${
            step === s ? "opacity-100" : "opacity-0"
          }`}
          style={{ backgroundImage: STEP_GLOWS[s] }}
        />
      ))}

      <div className="relative z-10 flex-1 flex flex-col min-h-0">
        <AppHeader
          t={t}
          title=""
          onBack={displayStep !== "welcome" ? goBack : allowClose ? onClose : undefined}
        />

        <div className="flex-1 min-h-0 overflow-y-auto px-5 pb-5">
          <div className="relative mx-auto w-full max-w-[460px] min-h-full flex flex-col">
            <div className="absolute top-2 left-1/2 -translate-x-1/2 flex items-center justify-center pointer-events-none z-10">
              <div className="animate-onboarding-float">
                <GeezaLogo mode="off" height={34} />
              </div>
            </div>

            <div
              key={displayStep}
              className={`flex-1 flex flex-col motion-fade-soft duration-[450ms] ${
                stepTransitioning
                  ? "opacity-0 blur-[4px] pointer-events-none"
                  : "opacity-100 blur-0 animate-text-in"
              }`}
            >

              {displayStep === "welcome" && (
                <div className="relative flex-1 flex flex-col items-center justify-center text-center px-2">
                  <div className="relative w-full grid items-center">
                    <div
                      className={`col-start-1 row-start-1 w-full flex flex-col items-center text-center motion-fade-soft duration-[800ms] ${
                        langPicked ? "opacity-0 blur-[4px] pointer-events-none" : "opacity-100 blur-0"
                      }`}
                    >
                      <h2 className="text-[26px] leading-tight font-semibold tracking-[-0.025em] text-white text-center">
                        Выбери язык
                      </h2>
                      <p className="mt-1.5 text-[15px] font-medium text-white/45 text-center">
                        Choose language
                      </p>

                      <div className="mt-7 grid grid-cols-2 gap-3 w-full max-w-[300px] mx-auto">
                        {(
                          [
                            { value: "ru" as Lang, label: t.langRussian, flag: "RU" },
                            { value: "en" as Lang, label: t.langEnglish, flag: "US" },
                          ] as const
                        ).map((item) => (
                          <button
                            key={item.value}
                            type="button"
                            tabIndex={langPicked ? -1 : 0}
                            onClick={() => {
                              onLangChange(item.value);
                              setLangPicked(true);
                            }}
                            className="group flex flex-col items-center justify-center gap-2.5 py-4 px-3 rounded-[20px] bg-white/[0.04] hover:bg-white/[0.09] border border-white/[0.08] hover:border-[#0A84FF]/50 transition-all duration-[550ms] ease-swift cursor-pointer active:scale-[0.97]"
                          >
                            <CountryFlag code={item.flag} size={28} />
                            <span className="text-[14px] font-medium text-white/85 group-hover:text-white motion-colors text-center">
                              {item.label}
                            </span>
                          </button>
                        ))}
                      </div>
                    </div>

                    <div
                      className={`col-start-1 row-start-1 motion-fade-soft duration-[800ms] ${
                        langPicked ? "opacity-100 blur-0" : "opacity-0 blur-[4px] pointer-events-none"
                      }`}
                    >
                      {langPicked && (
                        <WelcomeTypewriter
                          helloText={t.onboardingWelcomeHello}
                          setupText={t.onboardingWelcomeSetup}
                          actionLabel={t.onboardingStart}
                          onContinue={() => setStep("engines")}
                        />
                      )}
                    </div>
                  </div>
                </div>
              )}

              {displayStep === "engines" && (
                <div className="flex-1 flex flex-col justify-center pb-14">
                  <div className="text-center mb-6">
                    <h2 className="text-[24px] font-semibold tracking-[-0.025em] text-white">
                      {t.onboardingEnginesTitle}
                    </h2>
                  </div>

                  <div className="space-y-3">
                    <EngineCard
                      t={t}
                      icon={<Flame className="w-4.5 h-4.5 text-[#0A84FF]" />}
                      iconBg="bg-[#0A84FF]/14"
                      accent="bg-[#0A84FF]"
                      title="Zapret"
                      phase={zapretPhase}
                      version={zapretVersion}
                      latest={zapretLatest}
                      onRetry={() => void runZapretDownload()}
                    />
                    <EngineCard
                      t={t}
                      icon={<Cpu className="w-4.5 h-4.5 text-[#0A84FF]" />}
                      iconBg="bg-[#0A84FF]/14"
                      accent="bg-[#0A84FF]"
                      title="sing-box"
                      phase={singBoxPhase}
                      version={singBoxVersion}
                      latest={singBoxLatest}
                      onRetry={() => void runSingBoxDownload()}
                    />
                  </div>

                  {!enginesBusy && !zapretUsable && (
                    <div className="mt-4 p-3 rounded-[16px] bg-[#FF453A]/[0.07] border border-[#FF453A]/20 flex items-start gap-2.5">
                      <AlertTriangle className="w-4 h-4 text-[#FF453A] shrink-0 mt-0.5" />
                      <p className="text-[12px] leading-snug text-white/55">
                        {t.onboardingEngineZapretRequired}
                      </p>
                    </div>
                  )}

                  <div className="mt-7 grid items-center">
                    <div
                      className={`col-start-1 row-start-1 transition-[opacity,transform,filter] duration-[800ms] ease-[cubic-bezier(0.25,0.1,0.25,1)] ${
                        !enginesBusy
                          ? "opacity-100 translate-y-0 blur-0"
                          : "opacity-0 translate-y-1.5 blur-[3px] pointer-events-none"
                      }`}
                    >
                      {zapretUsable ? (
                        <button
                          type="button"
                          tabIndex={!enginesBusy ? 0 : -1}
                          onClick={() => setStep("test")}
                          className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[14px] shadow-[0_8px_28px_rgba(10,132,255,0.35)] transition-all duration-[550ms] ease-swift cursor-pointer active:scale-[0.985]"
                        >
                          {t.onboardingEnginesNext}
                          <ArrowRight className="w-4 h-4" />
                        </button>
                      ) : (
                        <button
                          type="button"
                          tabIndex={!enginesBusy ? 0 : -1}
                          onClick={() => {
                            setSkippedTest(true);
                            setStep("vpn");
                          }}
                          className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-white/[0.07] hover:bg-white/[0.12] text-white/80 font-semibold text-[14px] transition-colors cursor-pointer"
                        >
                          {t.onboardingEnginesSkipZapret}
                          <ArrowRight className="w-4 h-4" />
                        </button>
                      )}
                    </div>

                    <div
                      className={`col-start-1 row-start-1 w-full flex items-center justify-center gap-2 py-3 rounded-full bg-white/[0.04] text-white/35 text-[13px] font-medium transition-[opacity,filter] duration-[600ms] ease-swift ${
                        enginesBusy
                          ? "opacity-100 blur-0"
                          : "opacity-0 blur-[3px] pointer-events-none"
                      }`}
                    >
                      <Loader2 className="w-4 h-4 animate-spin" />
                      {t.onboardingEngineDownloading}
                    </div>
                  </div>
                </div>
              )}

              {displayStep === "test" && (
                <div className="flex-1 flex flex-col justify-center pb-14">
                  <div className="text-center mb-6">
                    <h2 className="text-[24px] font-semibold tracking-[-0.025em] text-white">
                      {t.onboardingTestTitle}
                    </h2>
                  </div>

                  {!status.isAdmin ? (
                    <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-5 space-y-4">
                      <div className="flex items-start gap-3">
                        <ShieldAlert className="w-5 h-5 text-[#0A84FF] shrink-0 mt-0.5" />
                        <div>
                          <div className="text-[14px] font-semibold text-white/90">
                            {t.onboardingTestAdminTitle}
                          </div>
                          <p className="mt-1 text-[12px] leading-relaxed text-white/45">
                            {t.onboardingTestAdminDesc}
                          </p>
                        </div>
                      </div>
                      <button
                        type="button"
                        onClick={() =>
                          api.relaunchAsAdmin().catch((e) => console.error(translateError(t, e)))
                        }
                        className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[14px] shadow-[0_8px_28px_rgba(10,132,255,0.35)] transition-all duration-[550ms] ease-swift cursor-pointer active:scale-[0.985]"
                      >
                        <ShieldAlert className="w-4 h-4" />
                        {t.onboardingTestRestartAdmin}
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          setSkippedTest(true);
                          setStep("vpn");
                        }}
                        className="w-full py-2 rounded-full text-[12px] text-white/45 hover:text-white/80 transition-colors cursor-pointer"
                      >
                        {t.onboardingTestSkip}
                      </button>
                    </div>
                  ) : (
                    <>
                      <div className="rounded-[22px] bg-white/[0.03] border border-white/[0.07] p-6 flex flex-col items-center text-center">
                        <div className="relative w-[104px] h-[104px]">
                          <svg className="w-full h-full -rotate-90" viewBox="0 0 104 104">
                            <circle
                              cx="52"
                              cy="52"
                              r="44"
                              fill="none"
                              stroke="rgba(255,255,255,0.08)"
                              strokeWidth="7.5"
                            />
                            <circle
                              cx="52"
                              cy="52"
                              r="44"
                              fill="none"
                              stroke="#0A84FF"
                              strokeWidth="7.5"
                              strokeLinecap="round"
                              strokeDasharray={2 * Math.PI * 44}
                              strokeDashoffset={
                                2 * Math.PI * 44 * (1 - (testDone ? 100 : percent) / 100)
                              }
                              className="transition-[stroke-dashoffset] duration-700 ease-swift"
                            />
                          </svg>
                          <div className="absolute inset-0 flex items-center justify-center">
                            <span
                              className={`text-[17px] font-mono font-semibold text-white/90 transition-all duration-300 ease-swift ${
                                testDone ? "opacity-0 scale-75" : "opacity-100 scale-100"
                              }`}
                            >
                              {percent}%
                            </span>

                            <span
                              className={`absolute inset-[6px] rounded-full bg-[#0A84FF] shadow-[0_0_26px_rgba(10,132,255,0.45)] flex items-center justify-center transition-all duration-[750ms] ease-swift ${
                                testDone
                                  ? "opacity-100 scale-100"
                                  : "opacity-0 scale-50 pointer-events-none"
                              }`}
                            >
                              <Check
                                className={`w-9 h-9 text-white stroke-[2.75] transition-all duration-500 delay-150 ease-swift ${
                                  testDone ? "opacity-100 scale-100" : "opacity-0 scale-50"
                                }`}
                              />
                            </span>
                          </div>
                        </div>

                        <div className="mt-4 text-[13px] font-medium text-white/75 min-h-[20px]">
                          {testError
                            ? t.onboardingTestFailed
                            : testDone
                            ? t.onboardingEngineReady
                            : testProgress && testProgress.totalCount > 0
                            ? fmt(t.onboardingTestCounter, {
                                current: testProgress.currentIndex,
                                total: testProgress.totalCount,
                              })
                            : t.onboardingTestStarting}
                        </div>

                        <div className="mt-4 w-full h-2 rounded-full bg-white/[0.08] overflow-hidden relative">
                          <div
                            className="h-full rounded-full bg-[#0A84FF] transition-all duration-700 ease-swift"
                            style={{ width: `${testDone ? 100 : percent}%` }}
                          />
                        </div>
                      </div>

                      <div className="mt-7">
                        <div className="grid items-center">
                          <div
                            className={`col-start-1 row-start-1 transition-[opacity,transform,filter] duration-[800ms] ease-[cubic-bezier(0.25,0.1,0.25,1)] ${
                              testDone
                                ? "opacity-100 translate-y-0 blur-0"
                                : "opacity-0 translate-y-1.5 blur-[3px] pointer-events-none"
                            }`}
                          >
                            <button
                              type="button"
                              tabIndex={testDone ? 0 : -1}
                              onClick={() => setStep("vpn")}
                              className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[14px] shadow-[0_8px_28px_rgba(10,132,255,0.35)] transition-all duration-[550ms] ease-swift cursor-pointer active:scale-[0.985]"
                            >
                              {t.onboardingVpnNext}
                              <ArrowRight className="w-4 h-4" />
                            </button>
                          </div>

                          <div
                            className={`col-start-1 row-start-1 transition-[opacity,filter] duration-[600ms] ease-swift ${
                              !testDone
                                ? "opacity-100 blur-0"
                                : "opacity-0 blur-[3px] pointer-events-none"
                            }`}
                          >
                            {testError ? (
                              <div className="space-y-2">
                                <button
                                  type="button"
                                  tabIndex={!testDone ? 0 : -1}
                                  onClick={() => void startTest()}
                                  className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[14px] shadow-[0_8px_28px_rgba(10,132,255,0.35)] transition-all duration-[550ms] ease-swift cursor-pointer active:scale-[0.985]"
                                >
                                  <RefreshCw className="w-4 h-4" />
                                  {t.onboardingTestRestart}
                                </button>
                                <button
                                  type="button"
                                  tabIndex={!testDone ? 0 : -1}
                                  onClick={() => {
                                    setSkippedTest(true);
                                    setStep("vpn");
                                  }}
                                  className="w-full py-2 rounded-full text-[12px] text-white/45 hover:text-white/80 transition-colors cursor-pointer"
                                >
                                  {t.onboardingTestSkip}
                                </button>
                              </div>
                            ) : (
                              <button
                                type="button"
                                tabIndex={!testDone ? 0 : -1}
                                onClick={() => void cancelAndSkipTest()}
                                className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-white/[0.06] hover:bg-white/[0.11] text-white/70 font-medium text-[13px] transition-colors cursor-pointer"
                              >
                                {t.onboardingTestCancel}
                              </button>
                            )}
                          </div>
                        </div>
                      </div>
                    </>
                  )}
                </div>
              )}

              {displayStep === "vpn" && (
                <div className="flex-1 flex flex-col justify-center pb-14">
                  <div className="text-center mb-6">
                    <h2 className="text-[24px] font-semibold tracking-[-0.025em] text-white">
                      {t.onboardingVpnTitle}
                    </h2>
                  </div>

                  {!status.singBoxInstalled && (
                    <div className="mb-3 p-3 rounded-[16px] bg-white/[0.03] border border-white/[0.07] flex items-center justify-between gap-3">
                      <div className="flex items-center gap-2 min-w-0">
                        <AlertTriangle className="w-4 h-4 text-[#0A84FF] shrink-0" />
                        <span className="text-[12px] text-white/60 leading-snug">
                          {t.onboardingVpnSingBoxMissing}
                        </span>
                      </div>
                      <button
                        type="button"
                        disabled={singBoxBusy || singBoxPhase === "downloading"}
                        onClick={() => void handleDownloadSingBox()}
                        className="flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#0A84FF]/18 hover:bg-[#0A84FF]/28 text-[#5eb0ff] text-[12px] font-medium shrink-0 transition-colors cursor-pointer disabled:opacity-50"
                      >
                        {singBoxBusy ? (
                          <Loader2 className="w-3.5 h-3.5 animate-spin" />
                        ) : (
                          <Download className="w-3.5 h-3.5" />
                        )}
                        {t.onboardingVpnDownloadSingBox}
                      </button>
                    </div>
                  )}

                  <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-4 space-y-3">
                    <textarea
                      value={vpnInput}
                      onChange={(e) => {
                        setVpnInput(e.target.value);
                        if (vpnError) setVpnError(null);
                        if (vpnImported) setVpnImported(false);
                      }}
                      rows={1}
                      placeholder={t.importPlaceholder}
                      className="w-full resize-none rounded-[14px] bg-black/45 border border-white/[0.08] px-3.5 py-2.5 text-[12.5px] font-mono text-white/90 placeholder:text-white/25 focus:outline-none focus:border-[#0A84FF]/60 transition leading-relaxed"
                    />
                    <button
                      type="button"
                      disabled={!vpnInput.trim() || vpnImporting}
                      onClick={() => void handleImportVpn()}
                      className="w-full flex items-center justify-center gap-2 py-2.5 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[13px] transition-all duration-[550ms] ease-swift cursor-pointer disabled:opacity-35 disabled:cursor-not-allowed"
                    >
                      {vpnImporting ? (
                        <Loader2 className="w-4 h-4 animate-spin" />
                      ) : (
                        <Server className="w-4 h-4" />
                      )}
                      {vpnImporting ? t.onboardingVpnImporting : t.onboardingVpnImport}
                    </button>
                    {vpnError && (
                      <p className="text-[12px] text-[#ff867e] animate-text-in text-center">
                        {vpnError}
                      </p>
                    )}
                    {vpnImported && config.vpnProfiles.length > 0 && (
                      <div className="flex items-center justify-between gap-2 px-3 py-2 rounded-[12px] bg-[#0A84FF]/12 border border-[#0A84FF]/25 animate-text-in">
                        <span className="flex items-center gap-2 text-[12px] text-white/90">
                          <span className="w-4 h-4 rounded-full bg-[#0A84FF] text-white flex items-center justify-center">
                            <Check className="w-2.5 h-2.5 stroke-[3]" />
                          </span>
                          {t.onboardingVpnImported}
                        </span>
                        <span className="text-[11px] font-mono text-white/55">
                          {fmt(t.onboardingVpnProfilesCount, { count: config.vpnProfiles.length })}
                        </span>
                      </div>
                    )}
                  </div>

                  {config.vpnProfiles.length > 0 && !vpnImported && (
                    <div className="mt-3 text-center text-[11px] font-mono text-white/35">
                      {fmt(t.onboardingVpnProfilesCount, { count: config.vpnProfiles.length })}
                    </div>
                  )}

                  <div className="mt-7 grid grid-cols-2 gap-2.5">
                    <button
                      type="button"
                      onClick={() => setStep("finish")}
                      className="py-3 rounded-full bg-white/[0.06] hover:bg-white/[0.11] text-white/75 font-semibold text-[14px] transition-colors cursor-pointer"
                    >
                      {t.onboardingVpnSkip}
                    </button>
                    <button
                      type="button"
                      onClick={() => setStep("finish")}
                      className="flex items-center justify-center gap-2 py-3 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[14px] shadow-[0_8px_28px_rgba(10,132,255,0.35)] transition-all duration-[550ms] ease-swift cursor-pointer active:scale-[0.985]"
                    >
                      {t.onboardingVpnNext}
                    </button>
                  </div>
                </div>
              )}

              {displayStep === "finish" && (
                <div className="flex-1 flex flex-col justify-center pb-10">
                  <div className="text-center mb-6">
                    <h2 className="text-[24px] font-semibold tracking-[-0.025em] text-white">
                      {t.onboardingFinishTitle}
                    </h2>
                  </div>

                  <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] overflow-hidden animate-text-in">
                    <SummaryRow
                      icon={<Flame className="w-4 h-4 text-[#0A84FF]" />}
                      label={t.onboardingFinishZapret}
                      value={
                        status.zapretDirValid
                          ? zapretVersion ?? t.installed
                          : t.notInstalled
                      }
                      ok={status.zapretDirValid}
                    />
                    <SummaryRow
                      icon={<ShieldCheck className="w-4 h-4 text-[#0A84FF]" />}
                      label={t.onboardingFinishStrategy}
                      value={selectedStrategy ?? t.onboardingFinishNoStrategy}
                      ok={Boolean(selectedStrategy)}
                    />
                    <SummaryRow
                      icon={<Cpu className="w-4 h-4 text-[#0A84FF]" />}
                      label={t.onboardingFinishSingBox}
                      value={
                        status.singBoxInstalled
                          ? singBoxVersion ?? t.installed
                          : t.notInstalled
                      }
                      ok={status.singBoxInstalled}
                    />
                    <SummaryRow
                      icon={<Server className="w-4 h-4 text-[#0A84FF]" />}
                      label={t.onboardingFinishVpn}
                      value={
                        config.vpnProfiles.length > 0
                          ? fmt(t.onboardingFinishVpnCount, {
                              count: config.vpnProfiles.length,
                            })
                          : t.onboardingFinishVpnNone
                      }
                      ok={config.vpnProfiles.length > 0}
                    />
                  </div>

                  {canLaunch && (
                    <div className="mt-3 rounded-[18px] bg-white/[0.03] border border-white/[0.07] overflow-hidden animate-text-in">
                      <ToggleRow
                        title={t.onboardingFinishAutoLaunch}
                        description={t.onboardingFinishAutoLaunchDesc}
                        checked={launchZapret}
                        onChange={setLaunchZapret}
                      />
                    </div>
                  )}

                  {!canLaunch && status.zapretDirValid && Boolean(selectedStrategy) && !status.isAdmin && (
                    <div className="mt-3 px-3.5 py-2.5 rounded-[14px] bg-white/[0.03] border border-white/[0.06] flex items-center gap-2 text-[12px] text-white/45 animate-text-in">
                      <ShieldAlert className="w-4 h-4 text-[#0A84FF] shrink-0" />
                      {t.onboardingFinishAdminHint}
                    </div>
                  )}

                  <div className="mt-7">
                    <button
                      type="button"
                      disabled={finishing}
                      onClick={() => void finish(canLaunch && launchZapret)}
                      className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[14px] shadow-[0_8px_28px_rgba(10,132,255,0.35)] transition-all duration-[550ms] ease-swift cursor-pointer disabled:opacity-60 active:scale-[0.985]"
                    >
                      {finishing ? (
                        <Loader2 className="w-4 h-4 animate-spin" />
                      ) : canLaunch && launchZapret ? (
                        <Rocket className="w-4 h-4" />
                      ) : (
                        <Check className="w-4 h-4 stroke-[2.75]" />
                      )}
                      {canLaunch && launchZapret
                        ? t.onboardingFinishLaunch
                        : t.onboardingFinishOpen}
                    </button>
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};

const WelcomeTypewriter: React.FC<{
  helloText: string;
  setupText: string;
  actionLabel: string;
  onContinue: () => void;
}> = ({ helloText, setupText, actionLabel, onContinue }) => {
  const [helloCount, setHelloCount] = useState(0);
  const [setupCount, setSetupCount] = useState(0);
  const [typingDone, setTypingDone] = useState(false);

  useEffect(() => {
    setHelloCount(0);
    setSetupCount(0);
    setTypingDone(false);

    let cancelled = false;
    let timerId: number | undefined;

    const tickHello = (idx: number) => {
      if (cancelled) return;
      if (idx <= helloText.length) {
        setHelloCount(idx);
        timerId = window.setTimeout(() => tickHello(idx + 1), 75);
      } else {
        timerId = window.setTimeout(() => tickSetup(1), 450);
      }
    };

    const tickSetup = (idx: number) => {
      if (cancelled) return;
      if (idx <= setupText.length) {
        setSetupCount(idx);
        timerId = window.setTimeout(() => tickSetup(idx + 1), 60);
      } else {
        timerId = window.setTimeout(() => {
          if (!cancelled) setTypingDone(true);
        }, 400);
      }
    };

    timerId = window.setTimeout(() => tickHello(1), 350);

    return () => {
      cancelled = true;
      if (timerId !== undefined) window.clearTimeout(timerId);
    };
  }, [helloText, setupText]);

  const brandIndex = setupText.lastIndexOf("Geeza");
  const cursorOnHello = setupCount === 0;
  const cursorOnSetup = setupCount > 0;

  const renderAnimatedChars = (text: string, count: number, accentBrand = false) =>
    text
      .slice(0, count)
      .split("")
      .map((ch, i) => {
        const isAccent = accentBrand && brandIndex >= 0 && i >= brandIndex;
        if (ch === " ") {
          return <React.Fragment key={i}> </React.Fragment>;
        }
        return (
          <span
            key={i}
            className={`inline-block animate-text-in ${
              isAccent ? "text-[#5eb0ff]" : ""
            }`}
          >
            {ch}
          </span>
        );
      });

  const renderCursor = (visible: boolean) => (
    <span
      className={`inline-block w-[2.5px] h-[0.88em] ml-1 align-[-0.1em] rounded-full bg-[#0A84FF] shadow-[0_0_12px_rgba(10,132,255,0.8)] transition-opacity duration-700 ease-out ${
        visible && !typingDone ? "opacity-100 animate-cursor-blink" : "opacity-0"
      }`}
    />
  );

  return (
    <div className="w-full flex flex-col items-center justify-center text-center">
      <div className="space-y-2 w-full">
        <div className="min-h-[38px] text-[30px] leading-[1.2] font-semibold tracking-[-0.025em] text-white flex items-center justify-center text-center">
          <span>
            {renderAnimatedChars(helloText, helloCount)}
            {cursorOnHello && renderCursor(true)}
          </span>
        </div>

        <div className="min-h-[34px] text-[24px] leading-[1.25] font-medium tracking-[-0.02em] text-white/75 flex items-center justify-center text-center">
          <span>
            {renderAnimatedChars(setupText, setupCount, true)}
            {cursorOnSetup && renderCursor(true)}
          </span>
        </div>
      </div>

      <div
        className={`mt-8 w-full max-w-[260px] transition-[opacity,transform] duration-[1100ms] ease-[cubic-bezier(0.25,0.1,0.25,1)] ${
          typingDone ? "opacity-100 translate-y-0" : "opacity-0 translate-y-2 pointer-events-none"
        }`}
      >
        <button
          type="button"
          tabIndex={typingDone ? 0 : -1}
          onClick={onContinue}
          className="w-full flex items-center justify-center gap-2 py-3 rounded-full bg-[#0A84FF] hover:bg-[#2b96ff] text-white font-semibold text-[14px] shadow-[0_8px_28px_rgba(10,132,255,0.35)] transition-all duration-[550ms] ease-swift cursor-pointer active:scale-[0.985]"
        >
          {actionLabel}
          <ArrowRight className="w-4 h-4" />
        </button>
      </div>
    </div>
  );
};

const EngineCard: React.FC<{
  t: Dict;
  icon: React.ReactNode;
  iconBg: string;
  accent: string;
  title: string;
  phase: EnginePhase;
  version: string | null;
  latest: string | null;
  onRetry: () => void;
}> = ({ t, icon, iconBg, accent, title, phase, version, latest, onRetry }) => {
  const busy = phase === "checking" || phase === "downloading" || phase === "idle";
  return (
    <div className="rounded-[20px] bg-white/[0.03] border border-white/[0.07] p-4 overflow-hidden">
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-3 min-w-0">
          <div
            className={`w-9 h-9 rounded-[13px] flex items-center justify-center shrink-0 ${iconBg}`}
          >
            {icon}
          </div>
          <div className="min-w-0 flex items-baseline gap-2">
            <span className="text-[14px] font-semibold text-white/90">{title}</span>
            {phase === "ready" && version && (
              <span className="text-[11px] font-mono text-white/35 animate-text-in">
                {version}
              </span>
            )}
          </div>
        </div>

        <div className="shrink-0 grid items-center justify-items-end">
          <span
            className={`col-start-1 row-start-1 w-6 h-6 rounded-full bg-[#0A84FF] text-white flex items-center justify-center shadow-[0_0_14px_rgba(10,132,255,0.4)] transition-all duration-[650ms] ease-swift ${
              phase === "ready"
                ? "opacity-100 scale-100"
                : "opacity-0 scale-50 pointer-events-none"
            }`}
            title={t.onboardingEngineReady}
          >
            <Check className="w-3.5 h-3.5 stroke-[2.75]" />
          </span>

          <div
            className={`col-start-1 row-start-1 motion-fade-soft duration-[500ms] ${
              phase !== "ready" ? "opacity-100 blur-0" : "opacity-0 blur-[3px] pointer-events-none"
            }`}
          >
            {phase === "error" ? (
              <span className="flex items-center gap-1 text-[12px] font-medium text-[#FF453A]">
                <AlertTriangle className="w-3.5 h-3.5" />
                {t.onboardingEngineFailed}
              </span>
            ) : phase === "downloading" ? (
              <span className="flex items-center gap-1.5 text-[12px] font-medium text-white/50">
                <Download className="w-3.5 h-3.5" />
                {t.onboardingEngineDownloading}
              </span>
            ) : (
              <span className="flex items-center gap-1.5 text-[12px] font-medium text-white/45">
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
                {t.onboardingEngineChecking}
              </span>
            )}
          </div>
        </div>
      </div>

      <div
        className={`grid motion-collapse ${
          busy ? "grid-rows-[1fr] opacity-100" : "grid-rows-[0fr] opacity-0 pointer-events-none"
        }`}
      >
        <div className="overflow-hidden">
          <div className="mt-3 h-2 rounded-full bg-white/[0.08] overflow-hidden relative">
            <div className={`h-full w-1/3 rounded-full ${accent} opacity-90 animate-onboarding-shimmer`} />
          </div>
        </div>
      </div>

      {phase === "error" && (
        <div className="mt-3 flex items-center justify-between gap-2">
          <span className="text-[11px] text-white/40">
            {latest ? fmt(t.onboardingEngineLatest, { version: latest }) : ""}
          </span>
          <button
            type="button"
            onClick={onRetry}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-white/[0.07] hover:bg-white/[0.13] text-[12px] font-medium text-white/80 transition-colors cursor-pointer"
          >
            <RefreshCw className="w-3.5 h-3.5" />
            {t.onboardingRetry}
          </button>
        </div>
      )}
    </div>
  );
};

const SummaryRow: React.FC<{
  icon: React.ReactNode;
  label: string;
  value: string;
  ok: boolean;
}> = ({ icon, label, value, ok }) => (
  <div className="flex items-center justify-between gap-3 px-4 py-3">
    <div className="flex items-center gap-2.5 min-w-0">
      <div className="w-7 h-7 rounded-[10px] bg-[#0A84FF]/12 flex items-center justify-center shrink-0">
        {icon}
      </div>
      <span className="text-[13px] font-medium text-white/85">{label}</span>
    </div>
    <span
      className={`flex items-center gap-1.5 text-[12px] font-mono truncate max-w-[60%] ${
        ok ? "text-white/75" : "text-white/35"
      }`}
    >
      <span className="truncate">{value}</span>
      {ok && (
        <span className="w-4 h-4 rounded-full bg-[#0A84FF] text-white flex items-center justify-center shrink-0">
          <Check className="w-2.5 h-2.5 stroke-[3]" />
        </span>
      )}
    </span>
  </div>
);
