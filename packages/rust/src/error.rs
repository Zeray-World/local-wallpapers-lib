//! 错误类型。
use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// 文件系统读写失败。
    Io(std::io::Error),
    /// 当前平台没有实现壁纸扫描。
    UnsupportedPlatform(String),
    /// 缩略图生成失败。
    Thumbnail(String),
    /// 等待创意工坊条目超时。
    WorkshopTimeout(String),
    /// 参数不合法。
    InvalidArgument(String),
    /// 其他错误（例如导出失败、缺少源文件）。
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "io error: {err}"),
            Error::UnsupportedPlatform(message) => write!(f, "{message}"),
            Error::Thumbnail(message) => write!(f, "{message}"),
            Error::WorkshopTimeout(message) => write!(f, "{message}"),
            Error::InvalidArgument(message) => write!(f, "{message}"),
            Error::Other(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}
