use std::error::Error;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::sync::{Arc, Mutex, mpsc};

use crate::threading::job::Job;
use crate::threading::worker::Worker;

#[derive(Debug)]
pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        let mut workers = Vec::with_capacity(size);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));

        for id in 0..size {
            workers.push(Worker::new(id, Arc::clone(&receiver)));
        }

        println!("Initialized a thread pool with {size} threads");

        ThreadPool { workers, sender }
    }

    pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {
        if size == 0 {
            return Err(PoolCreationError);
        }

        Ok(ThreadPool::new(size))
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);

        self.sender.send(Job::Executable(job)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        println!("Sending terminate message to all workers.");

        // Send termination signal to each worker
        for _ in &self.workers {
            self.sender.send(Job::Terminate).unwrap();
        }

        println!("Shutting down all workers.");

        for worker in self.workers.drain(..) {
            println!("Shutting down worker {}", worker.id());

            worker.join().unwrap();
        }
    }
}

#[derive(Debug)]
pub struct PoolCreationError;

impl Display for PoolCreationError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(
            f,
            "failed to create thread pool: size must be greater than 0"
        )
    }
}

impl Error for PoolCreationError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_threadpool_shutdown() {
        let counter = Arc::new(Mutex::new(0));

        {
            let pool = ThreadPool::new(4);

            // Submit jobs that increment counter
            for _ in 0..10 {
                let counter = Arc::clone(&counter);
                pool.execute(move || {
                    thread::sleep(Duration::from_millis(100));
                    let mut num = counter.lock().unwrap();
                    *num += 1;
                });
            }

            // Give jobs time to complete
            thread::sleep(Duration::from_secs(1));

            // Pool drops here - should shut down gracefully
        }

        // Verify all jobs completed
        let final_count = *counter.lock().unwrap();
        assert_eq!(final_count, 10, "All jobs should have completed");

        println!("Test passed - pool shut down gracefully");
    }

    #[test]
    fn test_threadpool_drops_without_hanging() {
        use std::time::Instant;

        let start = Instant::now();

        {
            let pool = ThreadPool::new(2);

            pool.execute(|| {
                thread::sleep(Duration::from_millis(100));
            });

            // Pool drops here
        }

        let elapsed = start.elapsed();

        // Should complete quickly (not hang forever)
        assert!(
            elapsed < Duration::from_secs(5),
            "Pool shutdown took too long: {:?}",
            elapsed
        );

        println!("Shutdown completed in {:?}", elapsed);
    }

    #[test]
    fn test_workers_actually_terminate() {
        use std::sync::{Arc, Mutex};
        use std::time::Duration;

        let active_workers = Arc::new(Mutex::new(0));

        {
            let pool = ThreadPool::new(4);

            // Each job increments counter when starting, decrements when done
            for _ in 0..8 {
                let active = Arc::clone(&active_workers);
                pool.execute(move || {
                    {
                        let mut count = active.lock().unwrap();
                        *count += 1;
                    }

                    std::thread::sleep(Duration::from_millis(100));

                    {
                        let mut count = active.lock().unwrap();
                        *count -= 1;
                    }
                });
            }

            // Wait for jobs to complete
            std::thread::sleep(Duration::from_millis(100));

            // Pool drops here - workers should terminate
        }

        // After drop, no workers should be active
        let final_count = *active_workers.lock().unwrap();
        assert_eq!(final_count, 0, "Workers still active after drop");
    }
}
