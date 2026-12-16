#[derive(Debug)]
pub enum ProfileDeleteError {
    NotFound,
    Io(std::io::Error),
}

impl std::fmt::Display for ProfileDeleteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "profile not found"),
            Self::Io(e) => write!(f, "failed to delete profile: {e}"),
        }
    }
}

impl std::error::Error for ProfileDeleteError {}

#[derive(Debug)]
pub enum ProfileCreateError {
    InvalidName,
    AlreadyExists,
    Io(Box<dyn std::error::Error>),
}

impl std::fmt::Display for ProfileCreateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidName => write!(f, "invalid profile name"),
            Self::AlreadyExists => write!(f, "profile already exists"),
            Self::Io(e) => write!(f, "failed to create profile: {e}"),
        }
    }
}

impl std::error::Error for ProfileCreateError {}

#[derive(Debug)]
pub enum ProfileRenameError {
    InvalidName,
    NotFound,
    AlreadyExists,
    Io(std::io::Error),
}

impl std::fmt::Display for ProfileRenameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidName => write!(f, "invalid profile name"),
            Self::NotFound => write!(f, "profile not found"),
            Self::AlreadyExists => write!(f, "profile already exists"),
            Self::Io(e) => write!(f, "failed to rename profile: {e}"),
        }
    }
}

impl std::error::Error for ProfileRenameError {}

#[derive(Debug)]
pub enum ProfileDuplicateError {
    InvalidName,
    NotFound,
    AlreadyExists,
    Io(std::io::Error),
}

impl std::fmt::Display for ProfileDuplicateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidName => write!(f, "invalid profile name"),
            Self::NotFound => write!(f, "profile not found"),
            Self::AlreadyExists => write!(f, "profile already exists"),
            Self::Io(e) => write!(f, "failed to duplicate profile: {e}"),
        }
    }
}

impl std::error::Error for ProfileDuplicateError {}
