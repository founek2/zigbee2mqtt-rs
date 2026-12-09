//! zigbee-herdsman's adapter queue (`utils/queue.js`, `Queue(concurrent).execute(fn, key)`):
//! at most `concurrent` jobs run at once, and jobs with the same key (a device's network
//! address) run one at a time, in the order they came.
//!
//! The next job to start is the oldest waiting one whose key isn't running, so a busy device
//! doesn't hold up requests to other devices. A job keeps its place until it ends: a request
//! holds it through the wait for its response.

use parking_lot::Mutex;
use std::future::Future;

use tokio::sync::oneshot;

pub(crate) struct RequestQueue {
    concurrent: usize,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// Waiting and running jobs, oldest first
    jobs: Vec<Job>,
    running: usize,
    next_id: u64,
}

struct Job {
    id: u64,
    key: Option<u16>,
    running: bool,
    /// Wakes the waiting job when it may start
    start: Option<oneshot::Sender<()>>,
}

impl RequestQueue {
    /// A queue running at most `concurrent` jobs at once (at least one).
    pub(crate) fn new(concurrent: u8) -> Self {
        Self {
            concurrent: usize::from(concurrent.max(1)),
            state: Mutex::default(),
        }
    }

    /// Runs `job` once a place is free and no job with the same `key` is running. Dropping the
    /// returned future, waiting or running, gives its place to the next job.
    pub(crate) async fn execute<T>(&self, key: Option<u16>, job: impl Future<Output = T>) -> T {
        let _place = self.enter(key).await;
        job.await
    }

    async fn enter(&self, key: Option<u16>) -> Place<'_> {
        let (place, start) = {
            let mut state = self.state.lock();
            let id = state.next_id;
            state.next_id += 1;
            state.jobs.push(Job {
                id,
                key,
                running: false,
                start: None,
            });
            let place = Place { queue: self, id };
            if state.next(self.concurrent) == Some(state.jobs.len() - 1) {
                state.run_last();
                return place;
            }
            let (tx, rx) = oneshot::channel();
            if let Some(job) = state.jobs.last_mut() {
                job.start = Some(tx);
            }
            (place, rx)
        };
        // the sender lives in the job, which only `place` removes
        let _ = start.await;
        place
    }

    /// The jobs waiting or running.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.state.lock().jobs.len()
    }
}

impl State {
    /// herdsman `#getNext`: the oldest waiting job whose key isn't running, while fewer than
    /// `concurrent` run.
    fn next(&self, concurrent: usize) -> Option<usize> {
        if self.running >= concurrent {
            return None;
        }
        self.jobs.iter().position(|job| {
            !job.running
                && job
                    .key
                    .is_none_or(|key| !self.jobs.iter().any(|j| j.running && j.key == Some(key)))
        })
    }

    fn run_last(&mut self) {
        if let Some(job) = self.jobs.last_mut() {
            job.running = true;
            self.running += 1;
        }
    }

    /// Starts every job that may run now.
    fn start_next(&mut self, concurrent: usize) {
        while let Some(i) = self.next(concurrent) {
            let job = &mut self.jobs[i];
            job.running = true;
            if let Some(start) = job.start.take() {
                let _ = start.send(());
            }
            self.running += 1;
        }
    }
}

/// A job's place in the queue: dropping it removes the job and starts the next ones.
struct Place<'a> {
    queue: &'a RequestQueue,
    id: u64,
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        let mut state = self.queue.state.lock();
        if let Some(i) = state.jobs.iter().position(|j| j.id == self.id) {
            if state.jobs.remove(i).running {
                state.running -= 1;
            }
            state.start_next(self.queue.concurrent);
        }
    }
}

#[cfg(test)]
mod tests;
