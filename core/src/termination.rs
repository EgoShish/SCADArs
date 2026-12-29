use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminationReason {
    UserInterrupt,       // Ctrl+C / Ctrl+Break
    ConsoleClosed,       // Закрытие окна консоли Windows
    TerminalHangup,      // SIGHUP в Unix
    ProcessTerminated,   // SIGTERM в Unix
    SystemSessionEnding, // Завершение сеанса или выключение Windows
}

/// Ожидает первый сигнал завершения от операционной системы.
pub async fn wait_for_os_signal() -> io::Result<TerminationReason> {
    #[cfg(windows)]
    {
        use tokio::signal::windows;

        let mut ctrl_c = windows::ctrl_c()?;
        let mut ctrl_break = windows::ctrl_break()?;
        let mut ctrl_close = windows::ctrl_close()?;
        let mut ctrl_shutdown = windows::ctrl_shutdown()?;
        let mut ctrl_logoff = windows::ctrl_logoff()?;

        tokio::select! {
            _ = ctrl_c.recv() => Ok(TerminationReason::UserInterrupt),
            _ = ctrl_break.recv() => Ok(TerminationReason::UserInterrupt),
            _ = ctrl_close.recv() => Ok(TerminationReason::ConsoleClosed),
            _ = ctrl_shutdown.recv() => Ok(TerminationReason::SystemSessionEnding),
            _ = ctrl_logoff.recv() => Ok(TerminationReason::SystemSessionEnding),
        }
    }

    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};

        let mut sigint = signal(SignalKind::interrupt())?;
        let mut sigterm = signal(SignalKind::terminate())?;
        let mut sighup = signal(SignalKind::hangup())?;

        tokio::select! {
            _ = sigint.recv() => Ok(TerminationReason::UserInterrupt),
            _ = sigterm.recv() => Ok(TerminationReason::ProcessTerminated),
            _ = sighup.recv() => Ok(TerminationReason::TerminalHangup),
        }
    }

    #[cfg(not(any(windows, unix)))]
    {
        tokio::signal::ctrl_c().await?;
        Ok(TerminationReason::UserInterrupt)
    }
}
