use crate::Flags;
use std::io;

impl Flags {
    /// Start explicitly requested profiling. Keep the guard alive until the work is done.
    pub fn profile(&self) -> io::Result<Profile> {
        let Some((cpu, heap)) = &self.profiles else {
            return Ok(Profile::default());
        };
        if !cpu.is_set() && !heap.is_set() {
            return Ok(Profile::default());
        }
        #[cfg(feature = "profiling")]
        {
            Profile::start(
                cpu.is_set().then(|| cpu.get()),
                heap.is_set().then(|| heap.get()),
            )
        }
        #[cfg(not(feature = "profiling"))]
        {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "enable the profiling feature to record profiles",
            ))
        }
    }
}

#[must_use = "profiling stops when the guard is dropped"]
#[derive(Default)]
pub struct Profile {
    #[cfg(feature = "profiling")]
    session: Option<enabled::Session>,
}
impl Profile {
    pub fn finish(mut self) -> io::Result<()> {
        self.stop()
    }
    fn stop(&mut self) -> io::Result<()> {
        #[cfg(feature = "profiling")]
        if let Some(session) = self.session.take() {
            return session.stop();
        }
        Ok(())
    }
}
impl Drop for Profile {
    fn drop(&mut self) {
        if let Err(e) = self.stop() {
            crate::errorf(e)
        }
    }
}

#[cfg(feature = "profiling")]
mod enabled {
    use super::*;
    #[cfg(unix)]
    use signal_hook::{
        consts::{SIGHUP, SIGINT, SIGTERM},
        iterator::{Handle, Signals},
    };
    #[cfg(unix)]
    use std::io::Write;
    use std::{
        fs::File,
        sync::atomic::{AtomicBool, Ordering},
        sync::{Arc, Mutex},
    };

    #[global_allocator]
    static ALLOCATOR: dhat::Alloc = dhat::Alloc;
    static ACTIVE: AtomicBool = AtomicBool::new(false);
    struct Exclusive;
    impl Drop for Exclusive {
        fn drop(&mut self) {
            ACTIVE.store(false, Ordering::Release)
        }
    }

    struct Recording {
        #[cfg(unix)]
        cpu: Option<(pprof::ProfilerGuard<'static>, File)>,
        _heap: Option<dhat::Profiler>,
        _lock: Exclusive,
    }
    impl Recording {
        fn save(self) -> io::Result<()> {
            // Exclude symbol resolution and report generation from heap statistics.
            drop(self._heap);
            #[cfg(unix)]
            if let Some((guard, mut file)) = self.cpu {
                use pprof::protos::Message;
                let report = guard.report().build().map_err(io::Error::other)?;
                let data = report.pprof().map_err(io::Error::other)?.encode_to_vec();
                file.write_all(&data)?;
                file.flush()?;
            }
            Ok(())
        }
    }
    pub(super) struct Session {
        recording: Arc<Mutex<Option<Recording>>>,
        #[cfg(unix)]
        listener: (Handle, std::thread::JoinHandle<()>),
    }
    impl Session {
        pub(super) fn stop(self) -> io::Result<()> {
            #[cfg(unix)]
            {
                self.listener.0.close();
                self.listener
                    .1
                    .join()
                    .map_err(|_| io::Error::other("profiling listener failed"))?;
            }
            let recording = self.recording.lock().unwrap().take();
            recording.map_or(Ok(()), Recording::save)
        }
    }
    impl Profile {
        pub(super) fn start(cpu: Option<String>, heap: Option<String>) -> io::Result<Self> {
            if cpu.is_some() && cpu == heap {
                return Err(io::Error::other("choose different CPU and heap paths"));
            }
            if ACTIVE.swap(true, Ordering::AcqRel) {
                return Err(io::Error::other("profiling already active"));
            }
            let lock = Exclusive;
            #[cfg(not(unix))]
            if cpu.is_some() {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    "CPU profiling requires Unix",
                ));
            }
            #[cfg(unix)]
            let cpu = if let Some(path) = cpu {
                let file = File::create(path)?;
                let guard = pprof::ProfilerGuardBuilder::default()
                    .frequency(100)
                    .blocklist(&["libc", "libgcc", "libpthread", "libunwind"])
                    .build()
                    .map_err(io::Error::other)?;
                Some((guard, file))
            } else {
                None
            };
            let heap = if let Some(path) = heap {
                File::create(&path)?;
                Some(dhat::Profiler::builder().file_name(path).build())
            } else {
                None
            };
            let recording = Arc::new(Mutex::new(Some(Recording {
                #[cfg(unix)]
                cpu,
                _heap: heap,
                _lock: lock,
            })));
            #[cfg(unix)]
            let listener = {
                let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP])?;
                let handle = signals.handle();
                let shared = Arc::clone(&recording);
                let thread = std::thread::Builder::new()
                    .name("zli-profile".into())
                    .spawn(move || {
                        if signals.forever().next().is_some() {
                            if let Some(r) = shared.lock().unwrap().take()
                                && let Err(e) = r.save()
                            {
                                crate::errorf(e)
                            }
                            std::process::exit(0)
                        }
                    })?;
                (handle, thread)
            };
            Ok(Self {
                session: Some(Session {
                    recording,
                    #[cfg(unix)]
                    listener,
                }),
            })
        }
    }
}
