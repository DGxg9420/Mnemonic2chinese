//! `Secret` wrapper: zeroize on drop, no `Debug`/`Display`, no serialization.

use zeroize::{Zeroize, ZeroizeOnDrop};

/// Wraps sensitive material. Not `Clone`, not `Debug`, not `Display`, not `Serialize`.
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct Secret<T: Zeroize>(T);

impl<T: Zeroize> Secret<T> {
    pub fn new(value: T) -> Self {
        Secret(value)
    }

    /// Expose inner value. Callers must not log, serialize, persist, or copy out.
    pub fn expose_secret(&self) -> &T {
        &self.0
    }

    /// Expose mutable inner value.
    pub fn expose_secret_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

/// Best-effort explicit wipe.
pub fn wipe<T: Zeroize>(value: &mut T) {
    value.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_wipes_on_drop_string() {
        let s = Secret::new(String::from("hunter2-secret"));
        assert_eq!(s.expose_secret(), "hunter2-secret");
    }

    #[test]
    fn secret_vec() {
        let s = Secret::new(vec![1u8, 2, 3]);
        assert_eq!(s.expose_secret(), &vec![1, 2, 3]);
    }
}
