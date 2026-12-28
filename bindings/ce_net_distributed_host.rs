//! Drop-in safe Rust FFI bindings for `libce_net_distributed_host.a` (built by `blood 0.0.23`).
//!
//! ABI matches `ce_net_distributed_host` `@export("cndh_*")` symbols built with:
//! `blood build ce_net_distributed_host --release --opt 3 --emit staticlib --emit-header include/ce_net_distributed_host.h`

/// Access scope for a distributed `ce://` host record under CE-SCOPE-20.
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Visibility {
    Private = 0,
    Invited = 1,
    Org = 2,
    Public = 3,
}

impl Visibility {
    /// Convert a raw C-ABI code into a [`Visibility`] (`None` on unknown code, fail-closed).
    #[inline]
    pub const fn from_u8(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Private),
            1 => Some(Self::Invited),
            2 => Some(Self::Org),
            3 => Some(Self::Public),
            _ => None,
        }
    }

    /// Encode this [`Visibility`] as its stable C-ABI `u8` discriminant.
    #[inline]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Authenticated caller role evaluated against a host record's [`Visibility`].
#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum CallerAccess {
    Anonymous = 0,
    InvitedPeer = 1,
    OrgMember = 2,
    Owner = 3,
}

impl CallerAccess {
    /// Convert a raw C-ABI code into a [`CallerAccess`] (`None` on unknown code, fail-closed).
    #[inline]
    pub const fn from_u8(code: u8) -> Option<Self> {
        match code {
            0 => Some(Self::Anonymous),
            1 => Some(Self::InvitedPeer),
            2 => Some(Self::OrgMember),
            3 => Some(Self::Owner),
            _ => None,
        }
    }

    /// Encode this [`CallerAccess`] as its stable C-ABI `u8` discriminant.
    #[inline]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

#[link(name = "ce_net_distributed_host", kind = "static")]
unsafe extern "C" {
    pub fn cndh_can_access(vis_code: u8, caller_code: u8) -> u8;
    pub fn cndh_is_valid_slug(slug_ptr: *const u8, slug_len: usize) -> u8;

    pub fn blood_last_trap_code() -> i32;
}

#[inline]
fn slice_ptr(s: &[u8]) -> (*const u8, usize) {
    if s.is_empty() {
        (core::ptr::null(), 0)
    } else {
        (s.as_ptr(), s.len())
    }
}

/// Enforces the strict CE-SCOPE-20 visibility matrix via `cndh_can_access`.
#[inline]
pub fn can_access(vis: Visibility, caller: CallerAccess) -> bool {
    unsafe { cndh_can_access(vis.as_u8(), caller.as_u8()) != 0 }
}

/// Evaluates raw CE-SCOPE-20 `vis_code` and `caller_code` values (fail-closed on unknown codes).
#[inline]
pub fn can_access_raw(vis_code: u8, caller_code: u8) -> bool {
    unsafe { cndh_can_access(vis_code, caller_code) != 0 }
}

/// Returns `true` iff `slug` is a valid lowercase `ce://` host slug
/// (`1..=63` ASCII `[a-z0-9-]`, no leading or trailing hyphen).
#[inline]
pub fn is_valid_slug(slug: &str) -> bool {
    is_valid_slug_bytes(slug.as_bytes())
}

/// Returns `true` iff `slug_bytes` is valid UTF-8 and a valid lowercase `ce://` host slug
/// (fail-closed on invalid UTF-8).
#[inline]
pub fn is_valid_slug_bytes(slug_bytes: &[u8]) -> bool {
    let (ptr, len) = slice_ptr(slug_bytes);
    unsafe { cndh_is_valid_slug(ptr, len) != 0 }
}

/// Return the last Blood runtime trap code on the current thread (`0` = no trap).
#[inline]
pub fn last_trap_code() -> i32 {
    unsafe { blood_last_trap_code() }
}
