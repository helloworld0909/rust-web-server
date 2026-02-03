pub type ExecutableJob = Box<dyn FnOnce() + Send + 'static>;

pub enum Job {
    Executable(ExecutableJob),
    Terminate,
}
