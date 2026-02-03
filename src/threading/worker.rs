use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

use crate::threading::job::Job;

#[derive(Debug)]
pub struct Worker {
    id: usize,
    thread: JoinHandle<()>,
}

impl Worker {
    pub fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || {
            loop {
                let job = receiver.lock().unwrap().recv().unwrap();

                match job {
                    Job::Executable(executable) => {
                        println!("Worker {id} got a job; executing.");
                        executable();
                    }
                    Job::Terminate => {
                        println!("Worker {id} was told to terminate.");
                        break;
                    }
                }
            }
        });

        Worker { id, thread }
    }

    pub fn id(&self) -> usize {
        self.id
    }

    pub fn join(self) -> thread::Result<()> {
        self.thread.join()
    }
}
