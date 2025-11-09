pub trait AsStrErr {
    type T;
    fn as_str_err(self) -> Result<Self::T, String>;
}

impl<T, E: ToString> AsStrErr for Result<T, E> {
    type T = T;

    fn as_str_err(self) -> Result<Self::T, String> {
        match self {
            Ok(v) => Ok(v),
            Err(e) => Err(e.to_string()),
        }
    }
}

pub trait PrefixStrErr {
    fn add_err_prefix(self, pfx: &str) -> Self;
}

impl<T> PrefixStrErr for Result<T, String> {
    fn add_err_prefix(self, pfx: &str) -> Self {
        match self {
            Ok(v) => Ok(v),
            Err(e) => Err(format!("{} {}", pfx, e)),
        }
    }
}
