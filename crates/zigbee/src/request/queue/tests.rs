use std::cell::RefCell;
use std::time::Duration;

use futures::future::join_all;

use super::*;

/// What the jobs did, in order: `a+` when `a` started, `a-` when it ended.
#[derive(Default)]
struct Log(RefCell<Vec<String>>);

impl Log {
    async fn job(&self, name: &str, ms: u64) {
        self.0.borrow_mut().push(format!("{name}+"));
        tokio::time::sleep(Duration::from_millis(ms)).await;
        self.0.borrow_mut().push(format!("{name}-"));
    }

    fn take(&self) -> Vec<String> {
        self.0.take()
    }
}

/// The most jobs running at once in `log`.
fn most_at_once(log: &[String]) -> usize {
    let (mut now, mut most) = (0, 0);
    for entry in log {
        if entry.ends_with('+') {
            now += 1;
            most = most.max(now);
        } else {
            now -= 1;
        }
    }
    most
}

#[tokio::test(start_paused = true)]
async fn at_most_concurrent_jobs_run_at_once() {
    let queue = RequestQueue::new(2);
    let log = Log::default();
    let names = ["a", "b", "c", "d", "e"];
    join_all(names.map(|n| queue.execute(None, log.job(n, 10)))).await;
    let log = log.take();
    assert_eq!(log.len(), 10);
    assert_eq!(most_at_once(&log), 2, "{log:?}");
}

#[tokio::test(start_paused = true)]
async fn jobs_of_one_key_run_one_at_a_time_in_order() {
    let queue = RequestQueue::new(16);
    let log = Log::default();
    join_all([
        queue.execute(Some(1), log.job("a1", 30)),
        queue.execute(Some(1), log.job("a2", 10)),
        queue.execute(Some(1), log.job("a3", 20)),
    ])
    .await;
    assert_eq!(log.take(), ["a1+", "a1-", "a2+", "a2-", "a3+", "a3-"]);
}

/// herdsman `#getNext` skips a job whose key is running: a device busy with a request doesn't
/// hold up the others.
#[tokio::test(start_paused = true)]
async fn a_busy_key_does_not_hold_up_other_keys() {
    let queue = RequestQueue::new(16);
    let log = Log::default();
    join_all([
        queue.execute(Some(1), log.job("a1", 30)),
        queue.execute(Some(1), log.job("a2", 10)),
        queue.execute(Some(2), log.job("b1", 10)),
        queue.execute(None, log.job("x", 5)),
    ])
    .await;
    assert_eq!(
        log.take(),
        ["a1+", "b1+", "x+", "x-", "b1-", "a1-", "a2+", "a2-"]
    );
}

/// With every place taken, the oldest waiting job that may run starts next.
#[tokio::test(start_paused = true)]
async fn the_oldest_waiting_job_starts_first() {
    let queue = RequestQueue::new(1);
    let log = Log::default();
    join_all([
        queue.execute(Some(1), log.job("a1", 10)),
        queue.execute(Some(2), log.job("b1", 10)),
        queue.execute(Some(1), log.job("a2", 10)),
        queue.execute(None, log.job("x", 10)),
    ])
    .await;
    assert_eq!(
        log.take(),
        ["a1+", "a1-", "b1+", "b1-", "a2+", "a2-", "x+", "x-"]
    );
}

#[tokio::test(start_paused = true)]
async fn a_dropped_job_gives_its_place_away() {
    let queue = RequestQueue::new(1);
    let log = Log::default();

    // dropped while running: the waiting job of the same key starts
    let running = tokio::time::timeout(
        Duration::from_millis(5),
        queue.execute(Some(1), log.job("a1", 1000)),
    );
    let (timed_out, ()) = tokio::join!(running, queue.execute(Some(1), log.job("a2", 10)));
    assert!(timed_out.is_err());
    assert_eq!(log.take(), ["a1+", "a2+", "a2-"]);
    assert_eq!(queue.len(), 0);

    // dropped while waiting: it never runs, and the queue forgets it
    let waiting = tokio::time::timeout(
        Duration::from_millis(5),
        queue.execute(Some(2), log.job("b2", 10)),
    );
    let ((), timed_out) = tokio::join!(queue.execute(Some(2), log.job("b1", 20)), waiting);
    assert!(timed_out.is_err());
    assert_eq!(log.take(), ["b1+", "b1-"]);
    assert_eq!(queue.len(), 0);
    queue.execute(Some(2), log.job("b3", 1)).await;
    assert_eq!(log.take(), ["b3+", "b3-"]);
}
