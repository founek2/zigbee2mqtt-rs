//! Tracked tasks: every task belongs to a component, which the shutdown cancels and waits for in
//! zigbee2mqtt's order (see `runtime.rs`).
//!
//! Not tracked on purpose: the adapter's own tasks (they live as long as its port), the log
//! forwarder and the log level follower (logging works until the process ends) and
//! `spawn_blocking` file writes (their caller awaits them).

use std::future::Future;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tokio_util::task::{TaskTracker, task_tracker::TaskTrackerToken};

/// The tasks of one component.
#[derive(Clone, Default)]
pub struct Tasks {
    tracker: TaskTracker,
    token: CancellationToken,
}

impl Tasks {
    pub fn new() -> Self {
        Self::default()
    }

    /// A component inside this one: cancelled with it, or on its own, and waited for on its own.
    pub fn child(&self) -> Self {
        Self {
            tracker: TaskTracker::new(),
            token: self.token.child_token(),
        }
    }

    /// Runs `task` until it ends or the component is cancelled.
    pub fn spawn<F>(&self, task: F) -> JoinHandle<()>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let token = self.token.clone();
        self.tracker.spawn(async move {
            tokio::select! {
                () = token.cancelled() => {}
                () = task => {}
            }
        })
    }

    /// Runs `task` to its end even when the component is cancelled (a request in flight, a task
    /// that watches [`Self::cancelled`] itself).
    pub fn spawn_to_end<F>(&self, task: F) -> JoinHandle<()>
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.tracker.spawn(task)
    }

    /// Counts as a task of the component while it is held: for a task spawned elsewhere (a
    /// WebSocket session, which axum spawns).
    pub fn track(&self) -> TaskTrackerToken {
        self.tracker.token()
    }

    pub fn cancel(&self) {
        self.token.cancel();
    }

    /// Resolves once the component is cancelled.
    pub async fn cancelled(&self) {
        self.token.cancelled().await;
    }

    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }

    /// Waits up to `deadline` for the tasks of the component to end; how many are still
    /// running after it (`0`: all ended).
    pub async fn wait(&self, deadline: Duration) -> usize {
        self.tracker.close();
        let _ = tokio::time::timeout(deadline, self.tracker.wait()).await;
        self.tracker.len()
    }

    /// Cancels the component and waits up to `deadline` for its tasks; those still running are
    /// logged as `{n} {what} did not end` and left behind.
    pub async fn stop(&self, what: &str, deadline: Duration) {
        self.cancel();
        let running = self.wait(deadline).await;
        if running > 0 {
            tracing::warn!("{running} {what} did not end");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn cancelled_tasks_end_and_tasks_to_the_end_are_waited_for() {
        let root = Tasks::new();
        let component = root.child();
        let looping = component.spawn(std::future::pending());
        let (tx, rx) = tokio::sync::oneshot::channel();
        component.spawn_to_end(async move {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let _ = tx.send(());
        });
        root.cancel();
        assert!(component.is_cancelled(), "cancelled with its parent");
        assert_eq!(
            component.wait(Duration::from_secs(1)).await,
            1,
            "one to the end"
        );
        assert!(looping.is_finished());
        assert_eq!(component.wait(Duration::from_secs(5)).await, 0);
        assert!(rx.await.is_ok(), "ran to its end");
    }

    #[tokio::test]
    async fn a_child_is_cancelled_on_its_own() {
        let root = Tasks::new();
        let (a, b) = (root.child(), root.child());
        a.cancel();
        assert!(a.is_cancelled() && !b.is_cancelled() && !root.is_cancelled());
    }
}
