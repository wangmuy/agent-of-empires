#[cfg(unix)]
mod platform {
    use std::io;
    use std::path::Path;

    use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
    use tokio::net::UnixListener as TokioUnixListener;
    use tokio::net::UnixStream as TokioUnixStream;

    pub type IpcReadHalf = OwnedReadHalf;
    pub type IpcWriteHalf = OwnedWriteHalf;

    pub struct IpcListener {
        inner: TokioUnixListener,
    }

    impl IpcListener {
        pub fn bind(path: &Path) -> io::Result<Self> {
            Ok(Self {
                inner: TokioUnixListener::bind(path)?,
            })
        }

        pub async fn accept(&mut self) -> io::Result<IpcStream> {
            let (stream, _addr) = self.inner.accept().await?;
            Ok(IpcStream { inner: stream })
        }
    }

    pub struct IpcStream {
        inner: TokioUnixStream,
    }

    impl IpcStream {
        pub async fn connect(path: &Path) -> io::Result<Self> {
            Ok(Self {
                inner: TokioUnixStream::connect(path).await?,
            })
        }

        pub fn into_split(self) -> (IpcReadHalf, IpcWriteHalf) {
            self.inner.into_split()
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::io;
    use std::path::Path;
    use std::pin::Pin;
    use std::task::{Context, Poll};

    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf, ReadHalf, WriteHalf};
    use tokio::net::windows::named_pipe::{
        ClientOptions, NamedPipeClient, NamedPipeServer, ServerOptions,
    };

    pub type IpcReadHalf = ReadHalf<IpcStream>;
    pub type IpcWriteHalf = WriteHalf<IpcStream>;

    pub struct IpcListener {
        pipe_name: String,
        server: NamedPipeServer,
    }

    impl IpcListener {
        pub fn bind(path: &Path) -> io::Result<Self> {
            let pipe_name = path_to_pipe_name(path);
            let server = ServerOptions::new()
                .first_pipe_instance(true)
                .create(&pipe_name)?;
            Ok(Self { pipe_name, server })
        }

        pub async fn accept(&mut self) -> io::Result<IpcStream> {
            self.server.connect().await?;
            let connected = std::mem::replace(
                &mut self.server,
                ServerOptions::new().create(&self.pipe_name)?,
            );
            Ok(IpcStream {
                inner: StreamInner::Server(connected),
            })
        }
    }

    enum StreamInner {
        Server(NamedPipeServer),
        Client(NamedPipeClient),
    }

    pub struct IpcStream {
        inner: StreamInner,
    }

    impl IpcStream {
        pub async fn connect(path: &Path) -> io::Result<Self> {
            let pipe_name = path_to_pipe_name(path);
            let client = loop {
                match ClientOptions::new().open(&pipe_name) {
                    Ok(c) => break c,
                    Err(e) if e.raw_os_error() == Some(231) => {
                        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                    }
                    Err(e) => return Err(e),
                }
            };
            Ok(Self {
                inner: StreamInner::Client(client),
            })
        }

        pub fn into_split(self) -> (IpcReadHalf, IpcWriteHalf) {
            tokio::io::split(self)
        }
    }

    impl AsyncRead for IpcStream {
        fn poll_read(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            match &mut self.get_mut().inner {
                StreamInner::Server(s) => Pin::new(s).poll_read(cx, buf),
                StreamInner::Client(c) => Pin::new(c).poll_read(cx, buf),
            }
        }
    }

    impl AsyncWrite for IpcStream {
        fn poll_write(
            self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            match &mut self.get_mut().inner {
                StreamInner::Server(s) => Pin::new(s).poll_write(cx, buf),
                StreamInner::Client(c) => Pin::new(c).poll_write(cx, buf),
            }
        }

        fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            match &mut self.get_mut().inner {
                StreamInner::Server(s) => Pin::new(s).poll_flush(cx),
                StreamInner::Client(c) => Pin::new(c).poll_flush(cx),
            }
        }

        fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            match &mut self.get_mut().inner {
                StreamInner::Server(s) => Pin::new(s).poll_shutdown(cx),
                StreamInner::Client(c) => Pin::new(c).poll_shutdown(cx),
            }
        }
    }

    fn path_to_pipe_name(path: &Path) -> String {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        format!(r"\\.\pipe\aoe-cockpit-{stem}")
    }
}

pub use platform::*;
