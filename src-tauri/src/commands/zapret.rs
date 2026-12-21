use crate::i18n::AppMessage;
use crate::models::{
    AppMode, RuntimeStatus, StrategyTestProgress, StrategyTestType, ZapretOptions,
    ZapretStrategyInfo,
};
use crate::orchestrator::AppState;
use crate::storage::save_config;
use crate::{win_sys, zapret};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};
#[tauri::command]
pub fn list_zapret_strategies(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<ZapretStrategyInfo>, AppMessage> {
    let dir = state.config.lock().unwrap().zapret_dir.clone();
    zapret::list_strategies(&dir)
}

#[tauri::command]
pub async fn select_zapret_strategy(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    strategy_file: String,
    apply_immediately: bool,
) -> Result<RuntimeStatus, AppMessage> {
    {
        let mut cfg = state.config.lock().unwrap();
        cfg.selected_strategy = Some(strategy_file.clone());
        save_config(&cfg)?;
    }
    state.push_log(
        Some(&app),
        "zapret",
        "info",
        AppMessage::new("log.strategySelected").with("strategy", strategy_file),
    );
    let current_mode = *state.mode.lock().unwrap();
    if apply_immediately || current_mode == AppMode::Zapret {
        return state.switch_mode(&app, AppMode::Zapret).await;
    }
    Ok(state.emit_status(&app))
}

#[tauri::command]
pub fn get_zapret_options(state: State<'_, Arc<AppState>>) -> ZapretOptions {
    let dir = state.config.lock().unwrap().zapret_dir.clone();
    zapret::read_options(&dir)
}

#[tauri::command]
pub async fn save_zapret_options(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    options: ZapretOptions,
) -> Result<ZapretOptions, AppMessage> {
    let dir = state.config.lock().unwrap().zapret_dir.clone();
    zapret::save_options(&dir, &options)?;
    state.push_log(
        Some(&app),
        "zapret",
        "info",
        AppMessage::new("log.zapretOptionsSaved")
            .with("gameFilter", options.game_filter_mode.clone())
            .with("youtubeWs", options.youtube_ws_mode.clone()),
    );
    if *state.mode.lock().unwrap() == AppMode::Zapret {
        state.switch_mode(&app, AppMode::Zapret).await?;
    }
    Ok(zapret::read_options(&dir))
}

#[tauri::command]
pub async fn set_zapret_ipset_mode(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    mode: String,
) -> Result<String, AppMessage> {
    let dir = state.config.lock().unwrap().zapret_dir.clone();
    let res = zapret::set_ipset_mode(&dir, &mode)?;
    state.push_log(
        Some(&app),
        "zapret",
        "info",
        AppMessage::new("log.ipsetModeChanged").with("mode", res.clone()),
    );
    if *state.mode.lock().unwrap() == AppMode::Zapret {
        state.switch_mode(&app, AppMode::Zapret).await?;
    }
    Ok(res)
}

#[tauri::command]
pub fn read_zapret_list(
    state: State<'_, Arc<AppState>>,
    file_name: String,
) -> Result<String, AppMessage> {
    let dir = state.config.lock().unwrap().zapret_dir.clone();
    zapret::read_list_file(&dir, &file_name)
}

#[tauri::command]
pub async fn save_zapret_list(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    file_name: String,
    content: String,
) -> Result<(), AppMessage> {
    let dir = state.config.lock().unwrap().zapret_dir.clone();
    zapret::save_list_file(&dir, &file_name, &content)?;
    state.push_log(
        Some(&app),
        "zapret",
        "info",
        AppMessage::new("log.zapretListSaved").with("file", file_name),
    );
    if *state.mode.lock().unwrap() == AppMode::Zapret {
        state.switch_mode(&app, AppMode::Zapret).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn start_strategy_test(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    test_type: StrategyTestType,
    selected_files: Vec<String>,
) -> Result<(), AppMessage> {
    if !win_sys::is_elevated() {
        return Err(AppMessage::new("err.testAdminRequired"));
    }
    if state.test_running.swap(true, Ordering::SeqCst) {
        return Err(AppMessage::new("err.testAlreadyRunning"));
    }
    state.test_cancel.store(false, Ordering::SeqCst);

    let paused_mode = match state.pause_silently(&app, true).await {
        Ok(mode) => mode,
        Err(error) => {
            state.test_running.store(false, Ordering::SeqCst);
            return Err(error);
        }
    };

    let dir = state.config.lock().unwrap().zapret_dir.clone();
    let st = Arc::clone(&state);
    let cancel = Arc::clone(&state.test_cancel);
    let app_handle = app.clone();

    let test_kind = match test_type {
        StrategyTestType::Standard => "testType.standard",
        StrategyTestType::Dpi => "testType.dpi",
    };
    state.push_log(
        Some(&app),
        "tester",
        "info",
        AppMessage::new("log.strategyTestStarted").with_msg("kind", &AppMessage::new(test_kind)),
    );
    state.emit_status(&app);

    tokio::spawn(async move {
        let res = zapret::run_strategy_tests(
            dir,
            test_type,
            selected_files,
            cancel,
            |progress: StrategyTestProgress| {
                let _ = app_handle.emit("strategy-test-progress", &progress);
            },
        )
        .await;

        match res {
            Ok(final_prog) => {
                if let Some(best) = &final_prog.best_strategy {
                    st.push_log(
                        Some(&app_handle),
                        "tester",
                        "success",
                        AppMessage::new("log.strategyTestFinishedBest").with("best", best.clone()),
                    );
                } else {
                    st.push_log(
                        Some(&app_handle),
                        "tester",
                        "warn",
                        AppMessage::new("log.strategyTestFinished"),
                    );
                }
            }
            Err(e) => {
                st.push_log(
                    Some(&app_handle),
                    "tester",
                    "error",
                    AppMessage::new("log.strategyTestFailed").with_msg("error", &e),
                );
                let _ = app_handle.emit("strategy-test-error", &e);
            }
        }
        st.emit_status(&app_handle);

        st.resume_silently(&app_handle, paused_mode).await;
        st.test_running.store(false, Ordering::SeqCst);
        st.emit_status(&app_handle);
    });

    Ok(())
}

#[tauri::command]
pub fn cancel_strategy_test(state: State<'_, Arc<AppState>>) {
    state.test_cancel.store(true, Ordering::SeqCst);
}
