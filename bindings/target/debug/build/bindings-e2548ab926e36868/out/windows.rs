#[allow(
    unused_variables,
    non_upper_case_globals,
    non_snake_case,
    unused_unsafe,
    non_camel_case_types,
    dead_code,
    clippy::all
)]
pub mod Windows {
    #[allow(
        unused_variables,
        non_upper_case_globals,
        non_snake_case,
        unused_unsafe,
        non_camel_case_types,
        dead_code,
        clippy::all
    )]
    pub mod Win32 {
        #[allow(
            unused_variables,
            non_upper_case_globals,
            non_snake_case,
            unused_unsafe,
            non_camel_case_types,
            dead_code,
            clippy::all
        )]
        pub mod Foundation {
            #[repr(transparent)]
            #[derive(
                :: std :: default :: Default,
                :: std :: clone :: Clone,
                :: std :: marker :: Copy,
                :: std :: cmp :: PartialEq,
                :: std :: cmp :: Eq,
                :: std :: fmt :: Debug,
            )]
            pub struct BOOL(pub i32);
            unsafe impl ::windows::Abi for BOOL {
                type Abi = Self;
                type DefaultType = Self;
            }
            impl BOOL {
                #[inline]
                pub fn as_bool(self) -> bool {
                    !(self.0 == 0)
                }
                #[inline]
                pub fn ok(self) -> ::windows::Result<()> {
                    if self.as_bool() {
                        Ok(())
                    } else {
                        Err(::windows::HRESULT::from_thread().into())
                    }
                }
                #[inline]
                #[track_caller]
                pub fn unwrap(self) {
                    self.ok().unwrap();
                }
                #[inline]
                #[track_caller]
                pub fn expect(self, msg: &str) {
                    self.ok().expect(msg);
                }
            }
            impl ::std::convert::From<BOOL> for bool {
                fn from(value: BOOL) -> Self {
                    value.as_bool()
                }
            }
            impl ::std::convert::From<&BOOL> for bool {
                fn from(value: &BOOL) -> Self {
                    value.as_bool()
                }
            }
            impl ::std::convert::From<bool> for BOOL {
                fn from(value: bool) -> Self {
                    if value {
                        BOOL(1)
                    } else {
                        BOOL(0)
                    }
                }
            }
            impl ::std::convert::From<&bool> for BOOL {
                fn from(value: &bool) -> Self {
                    (*value).into()
                }
            }
            impl ::std::cmp::PartialEq<bool> for BOOL {
                fn eq(&self, other: &bool) -> bool {
                    self.as_bool() == *other
                }
            }
            impl ::std::cmp::PartialEq<BOOL> for bool {
                fn eq(&self, other: &BOOL) -> bool {
                    *self == other.as_bool()
                }
            }
            impl std::ops::Not for BOOL {
                type Output = Self;
                fn not(self) -> Self::Output {
                    if self.as_bool() {
                        BOOL(0)
                    } else {
                        BOOL(1)
                    }
                }
            }
            impl<'a> ::windows::IntoParam<'a, BOOL> for bool {
                fn into_param(self) -> ::windows::Param<'a, BOOL> {
                    ::windows::Param::Owned(self.into())
                }
            }
            #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
            #[repr(transparent)]
            pub struct HANDLE(pub isize);
            impl HANDLE {}
            impl ::std::default::Default for HANDLE {
                fn default() -> Self {
                    Self(0)
                }
            }
            impl HANDLE {
                pub const NULL: Self = Self(0);
                pub fn is_null(&self) -> bool {
                    self.0 == 0
                }
            }
            impl ::std::fmt::Debug for HANDLE {
                fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    fmt.debug_struct("HANDLE").field("Value", &self.0).finish()
                }
            }
            impl ::std::cmp::PartialEq for HANDLE {
                fn eq(&self, other: &Self) -> bool {
                    self.0 == other.0
                }
            }
            impl ::std::cmp::Eq for HANDLE {}
            unsafe impl ::windows::Abi for HANDLE {
                type Abi = Self;
                type DefaultType = Self;
            }
            impl HANDLE {
                pub const INVALID: Self = Self(-1);
                pub fn is_invalid(&self) -> bool {
                    self.0 == -1
                }
            }
            #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
            #[repr(transparent)]
            pub struct HINSTANCE(pub isize);
            impl HINSTANCE {}
            impl ::std::default::Default for HINSTANCE {
                fn default() -> Self {
                    Self(0)
                }
            }
            impl HINSTANCE {
                pub const NULL: Self = Self(0);
                pub fn is_null(&self) -> bool {
                    self.0 == 0
                }
            }
            impl ::std::fmt::Debug for HINSTANCE {
                fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    fmt.debug_struct("HINSTANCE")
                        .field("Value", &self.0)
                        .finish()
                }
            }
            impl ::std::cmp::PartialEq for HINSTANCE {
                fn eq(&self, other: &Self) -> bool {
                    self.0 == other.0
                }
            }
            impl ::std::cmp::Eq for HINSTANCE {}
            unsafe impl ::windows::Abi for HINSTANCE {
                type Abi = Self;
                type DefaultType = Self;
            }
            #[repr(transparent)]
            #[derive(
                :: std :: default :: Default,
                :: std :: clone :: Clone,
                :: std :: marker :: Copy,
                :: std :: cmp :: PartialEq,
                :: std :: cmp :: Eq,
                :: std :: fmt :: Debug,
            )]
            pub struct NTSTATUS(pub u32);
            impl NTSTATUS {
                #[inline]
                pub const fn is_ok(self) -> bool {
                    self.0 & 0x8000_0000 == 0
                }
                #[inline]
                pub const fn is_err(self) -> bool {
                    !self.is_ok()
                }
                #[inline]
                pub const fn to_hresult(self) -> ::windows::HRESULT {
                    ::windows::HRESULT(self.0 | 0x1000_0000)
                }
                #[inline]
                pub fn ok(self) -> ::windows::Result<()> {
                    if self.is_ok() {
                        Ok(())
                    } else {
                        Err(::windows::Error::fast_error(self.to_hresult()))
                    }
                }
            }
            unsafe impl ::windows::Abi for NTSTATUS {
                type Abi = Self;
                type DefaultType = Self;
            }
            #[repr(transparent)]
            #[derive(
                :: std :: clone :: Clone,
                :: std :: marker :: Copy,
                :: std :: cmp :: Eq,
                :: std :: fmt :: Debug,
            )]
            pub struct PSTR(pub *mut u8);
            impl PSTR {
                pub const NULL: Self = Self(::std::ptr::null_mut());
                pub fn is_null(&self) -> bool {
                    self.0.is_null()
                }
            }
            impl ::std::default::Default for PSTR {
                fn default() -> Self {
                    Self(::std::ptr::null_mut())
                }
            }
            impl ::std::cmp::PartialEq for PSTR {
                fn eq(&self, other: &Self) -> bool {
                    self.0 == other.0
                }
            }
            unsafe impl ::windows::Abi for PSTR {
                type Abi = Self;
                type DefaultType = Self;
                fn drop_param(param: &mut ::windows::Param<'_, Self>) {
                    if let ::windows::Param::Boxed(value) = param {
                        if !value.0.is_null() {
                            unsafe {
                                ::std::boxed::Box::from_raw(value.0);
                            }
                        }
                    }
                }
            }
            impl<'a> ::windows::IntoParam<'a, PSTR> for &'a str {
                fn into_param(self) -> ::windows::Param<'a, PSTR> {
                    ::windows::Param::Boxed(PSTR(::std::boxed::Box::<[u8]>::into_raw(
                        self.bytes()
                            .chain(::std::iter::once(0))
                            .collect::<std::vec::Vec<u8>>()
                            .into_boxed_slice(),
                    ) as _))
                }
            }
            impl<'a> ::windows::IntoParam<'a, PSTR> for String {
                fn into_param(self) -> ::windows::Param<'a, PSTR> {
                    ::windows::Param::Boxed(PSTR(::std::boxed::Box::<[u8]>::into_raw(
                        self.bytes()
                            .chain(::std::iter::once(0))
                            .collect::<std::vec::Vec<u8>>()
                            .into_boxed_slice(),
                    ) as _))
                }
            }
            #[repr(transparent)]
            #[derive(
                :: std :: clone :: Clone,
                :: std :: marker :: Copy,
                :: std :: cmp :: Eq,
                :: std :: fmt :: Debug,
            )]
            pub struct PWSTR(pub *mut u16);
            impl PWSTR {
                pub const NULL: Self = Self(::std::ptr::null_mut());
                pub fn is_null(&self) -> bool {
                    self.0.is_null()
                }
            }
            impl ::std::default::Default for PWSTR {
                fn default() -> Self {
                    Self(::std::ptr::null_mut())
                }
            }
            impl ::std::cmp::PartialEq for PWSTR {
                fn eq(&self, other: &Self) -> bool {
                    self.0 == other.0
                }
            }
            unsafe impl ::windows::Abi for PWSTR {
                type Abi = Self;
                type DefaultType = Self;
                fn drop_param(param: &mut ::windows::Param<'_, Self>) {
                    if let ::windows::Param::Boxed(value) = param {
                        if !value.0.is_null() {
                            unsafe {
                                ::std::boxed::Box::from_raw(value.0);
                            }
                        }
                    }
                }
            }
            impl<'a> ::windows::IntoParam<'a, PWSTR> for &'a str {
                fn into_param(self) -> ::windows::Param<'a, PWSTR> {
                    ::windows::Param::Boxed(PWSTR(::std::boxed::Box::<[u16]>::into_raw(
                        self.encode_utf16()
                            .chain(::std::iter::once(0))
                            .collect::<std::vec::Vec<u16>>()
                            .into_boxed_slice(),
                    ) as _))
                }
            }
            impl<'a> ::windows::IntoParam<'a, PWSTR> for String {
                fn into_param(self) -> ::windows::Param<'a, PWSTR> {
                    ::windows::Param::Boxed(PWSTR(::std::boxed::Box::<[u16]>::into_raw(
                        self.encode_utf16()
                            .chain(::std::iter::once(0))
                            .collect::<std::vec::Vec<u16>>()
                            .into_boxed_slice(),
                    ) as _))
                }
            }
        }
        #[allow(
            unused_variables,
            non_upper_case_globals,
            non_snake_case,
            unused_unsafe,
            non_camel_case_types,
            dead_code,
            clippy::all
        )]
        pub mod Security {
            #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
            #[repr(C)]
            pub struct SECURITY_ATTRIBUTES {
                pub nLength: u32,
                pub lpSecurityDescriptor: *mut ::std::ffi::c_void,
                pub bInheritHandle: super::Foundation::BOOL,
            }
            impl SECURITY_ATTRIBUTES {}
            impl ::std::default::Default for SECURITY_ATTRIBUTES {
                fn default() -> Self {
                    Self {
                        nLength: 0,
                        lpSecurityDescriptor: ::std::ptr::null_mut(),
                        bInheritHandle: ::std::default::Default::default(),
                    }
                }
            }
            impl ::std::fmt::Debug for SECURITY_ATTRIBUTES {
                fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    fmt.debug_struct("SECURITY_ATTRIBUTES")
                        .field("nLength", &self.nLength)
                        .field("lpSecurityDescriptor", &self.lpSecurityDescriptor)
                        .field("bInheritHandle", &self.bInheritHandle)
                        .finish()
                }
            }
            impl ::std::cmp::PartialEq for SECURITY_ATTRIBUTES {
                fn eq(&self, other: &Self) -> bool {
                    self.nLength == other.nLength
                        && self.lpSecurityDescriptor == other.lpSecurityDescriptor
                        && self.bInheritHandle == other.bInheritHandle
                }
            }
            impl ::std::cmp::Eq for SECURITY_ATTRIBUTES {}
            unsafe impl ::windows::Abi for SECURITY_ATTRIBUTES {
                type Abi = Self;
                type DefaultType = Self;
            }
        }
        #[allow(
            unused_variables,
            non_upper_case_globals,
            non_snake_case,
            unused_unsafe,
            non_camel_case_types,
            dead_code,
            clippy::all
        )]
        pub mod Storage {
            #[allow(
                unused_variables,
                non_upper_case_globals,
                non_snake_case,
                unused_unsafe,
                non_camel_case_types,
                dead_code,
                clippy::all
            )]
            pub mod FileSystem {
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct VS_FIXEDFILEINFO {
                    pub dwSignature: u32,
                    pub dwStrucVersion: u32,
                    pub dwFileVersionMS: u32,
                    pub dwFileVersionLS: u32,
                    pub dwProductVersionMS: u32,
                    pub dwProductVersionLS: u32,
                    pub dwFileFlagsMask: u32,
                    pub dwFileFlags: VS_FIXEDFILEINFO_FILE_FLAGS,
                    pub dwFileOS: VS_FIXEDFILEINFO_FILE_OS,
                    pub dwFileType: VS_FIXEDFILEINFO_FILE_TYPE,
                    pub dwFileSubtype: VS_FIXEDFILEINFO_FILE_SUBTYPE,
                    pub dwFileDateMS: u32,
                    pub dwFileDateLS: u32,
                }
                impl VS_FIXEDFILEINFO {}
                impl ::std::default::Default for VS_FIXEDFILEINFO {
                    fn default() -> Self {
                        Self {
                            dwSignature: 0,
                            dwStrucVersion: 0,
                            dwFileVersionMS: 0,
                            dwFileVersionLS: 0,
                            dwProductVersionMS: 0,
                            dwProductVersionLS: 0,
                            dwFileFlagsMask: 0,
                            dwFileFlags: ::std::default::Default::default(),
                            dwFileOS: ::std::default::Default::default(),
                            dwFileType: ::std::default::Default::default(),
                            dwFileSubtype: ::std::default::Default::default(),
                            dwFileDateMS: 0,
                            dwFileDateLS: 0,
                        }
                    }
                }
                impl ::std::fmt::Debug for VS_FIXEDFILEINFO {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("VS_FIXEDFILEINFO")
                            .field("dwSignature", &self.dwSignature)
                            .field("dwStrucVersion", &self.dwStrucVersion)
                            .field("dwFileVersionMS", &self.dwFileVersionMS)
                            .field("dwFileVersionLS", &self.dwFileVersionLS)
                            .field("dwProductVersionMS", &self.dwProductVersionMS)
                            .field("dwProductVersionLS", &self.dwProductVersionLS)
                            .field("dwFileFlagsMask", &self.dwFileFlagsMask)
                            .field("dwFileFlags", &self.dwFileFlags)
                            .field("dwFileOS", &self.dwFileOS)
                            .field("dwFileType", &self.dwFileType)
                            .field("dwFileSubtype", &self.dwFileSubtype)
                            .field("dwFileDateMS", &self.dwFileDateMS)
                            .field("dwFileDateLS", &self.dwFileDateLS)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for VS_FIXEDFILEINFO {
                    fn eq(&self, other: &Self) -> bool {
                        self.dwSignature == other.dwSignature
                            && self.dwStrucVersion == other.dwStrucVersion
                            && self.dwFileVersionMS == other.dwFileVersionMS
                            && self.dwFileVersionLS == other.dwFileVersionLS
                            && self.dwProductVersionMS == other.dwProductVersionMS
                            && self.dwProductVersionLS == other.dwProductVersionLS
                            && self.dwFileFlagsMask == other.dwFileFlagsMask
                            && self.dwFileFlags == other.dwFileFlags
                            && self.dwFileOS == other.dwFileOS
                            && self.dwFileType == other.dwFileType
                            && self.dwFileSubtype == other.dwFileSubtype
                            && self.dwFileDateMS == other.dwFileDateMS
                            && self.dwFileDateLS == other.dwFileDateLS
                    }
                }
                impl ::std::cmp::Eq for VS_FIXEDFILEINFO {}
                unsafe impl ::windows::Abi for VS_FIXEDFILEINFO {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(
                    :: std :: cmp :: PartialEq,
                    :: std :: cmp :: Eq,
                    :: std :: marker :: Copy,
                    :: std :: clone :: Clone,
                    :: std :: default :: Default,
                    :: std :: fmt :: Debug,
                )]
                #[repr(transparent)]
                pub struct VS_FIXEDFILEINFO_FILE_FLAGS(pub u32);
                pub const VS_FF_DEBUG: VS_FIXEDFILEINFO_FILE_FLAGS =
                    VS_FIXEDFILEINFO_FILE_FLAGS(1u32);
                pub const VS_FF_PRERELEASE: VS_FIXEDFILEINFO_FILE_FLAGS =
                    VS_FIXEDFILEINFO_FILE_FLAGS(2u32);
                pub const VS_FF_PATCHED: VS_FIXEDFILEINFO_FILE_FLAGS =
                    VS_FIXEDFILEINFO_FILE_FLAGS(4u32);
                pub const VS_FF_PRIVATEBUILD: VS_FIXEDFILEINFO_FILE_FLAGS =
                    VS_FIXEDFILEINFO_FILE_FLAGS(8u32);
                pub const VS_FF_INFOINFERRED: VS_FIXEDFILEINFO_FILE_FLAGS =
                    VS_FIXEDFILEINFO_FILE_FLAGS(16u32);
                pub const VS_FF_SPECIALBUILD: VS_FIXEDFILEINFO_FILE_FLAGS =
                    VS_FIXEDFILEINFO_FILE_FLAGS(32u32);
                impl ::std::convert::From<u32> for VS_FIXEDFILEINFO_FILE_FLAGS {
                    fn from(value: u32) -> Self {
                        Self(value)
                    }
                }
                unsafe impl ::windows::Abi for VS_FIXEDFILEINFO_FILE_FLAGS {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                impl ::std::ops::BitOr for VS_FIXEDFILEINFO_FILE_FLAGS {
                    type Output = Self;
                    fn bitor(self, rhs: Self) -> Self {
                        Self(self.0 | rhs.0)
                    }
                }
                impl ::std::ops::BitAnd for VS_FIXEDFILEINFO_FILE_FLAGS {
                    type Output = Self;
                    fn bitand(self, rhs: Self) -> Self {
                        Self(self.0 & rhs.0)
                    }
                }
                impl ::std::ops::BitOrAssign for VS_FIXEDFILEINFO_FILE_FLAGS {
                    fn bitor_assign(&mut self, rhs: Self) {
                        self.0.bitor_assign(rhs.0)
                    }
                }
                impl ::std::ops::BitAndAssign for VS_FIXEDFILEINFO_FILE_FLAGS {
                    fn bitand_assign(&mut self, rhs: Self) {
                        self.0.bitand_assign(rhs.0)
                    }
                }
                #[derive(
                    :: std :: cmp :: PartialEq,
                    :: std :: cmp :: Eq,
                    :: std :: marker :: Copy,
                    :: std :: clone :: Clone,
                    :: std :: default :: Default,
                    :: std :: fmt :: Debug,
                )]
                #[repr(transparent)]
                pub struct VS_FIXEDFILEINFO_FILE_OS(pub i32);
                pub const VOS_UNKNOWN: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(0i32);
                pub const VOS_DOS: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(65536i32);
                pub const VOS_OS216: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(131072i32);
                pub const VOS_OS232: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(196608i32);
                pub const VOS_NT: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(262144i32);
                pub const VOS_WINCE: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(327680i32);
                pub const VOS__BASE: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(0i32);
                pub const VOS__WINDOWS16: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(1i32);
                pub const VOS__PM16: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(2i32);
                pub const VOS__PM32: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(3i32);
                pub const VOS__WINDOWS32: VS_FIXEDFILEINFO_FILE_OS = VS_FIXEDFILEINFO_FILE_OS(4i32);
                pub const VOS_DOS_WINDOWS16: VS_FIXEDFILEINFO_FILE_OS =
                    VS_FIXEDFILEINFO_FILE_OS(65537i32);
                pub const VOS_DOS_WINDOWS32: VS_FIXEDFILEINFO_FILE_OS =
                    VS_FIXEDFILEINFO_FILE_OS(65540i32);
                pub const VOS_OS216_PM16: VS_FIXEDFILEINFO_FILE_OS =
                    VS_FIXEDFILEINFO_FILE_OS(131074i32);
                pub const VOS_OS232_PM32: VS_FIXEDFILEINFO_FILE_OS =
                    VS_FIXEDFILEINFO_FILE_OS(196611i32);
                pub const VOS_NT_WINDOWS32: VS_FIXEDFILEINFO_FILE_OS =
                    VS_FIXEDFILEINFO_FILE_OS(262148i32);
                impl ::std::convert::From<i32> for VS_FIXEDFILEINFO_FILE_OS {
                    fn from(value: i32) -> Self {
                        Self(value)
                    }
                }
                unsafe impl ::windows::Abi for VS_FIXEDFILEINFO_FILE_OS {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(
                    :: std :: cmp :: PartialEq,
                    :: std :: cmp :: Eq,
                    :: std :: marker :: Copy,
                    :: std :: clone :: Clone,
                    :: std :: default :: Default,
                    :: std :: fmt :: Debug,
                )]
                #[repr(transparent)]
                pub struct VS_FIXEDFILEINFO_FILE_SUBTYPE(pub i32);
                pub const VFT2_UNKNOWN: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(0i32);
                pub const VFT2_DRV_PRINTER: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(1i32);
                pub const VFT2_DRV_KEYBOARD: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(2i32);
                pub const VFT2_DRV_LANGUAGE: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(3i32);
                pub const VFT2_DRV_DISPLAY: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(4i32);
                pub const VFT2_DRV_MOUSE: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(5i32);
                pub const VFT2_DRV_NETWORK: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(6i32);
                pub const VFT2_DRV_SYSTEM: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(7i32);
                pub const VFT2_DRV_INSTALLABLE: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(8i32);
                pub const VFT2_DRV_SOUND: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(9i32);
                pub const VFT2_DRV_COMM: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(10i32);
                pub const VFT2_DRV_INPUTMETHOD: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(11i32);
                pub const VFT2_DRV_VERSIONED_PRINTER: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(12i32);
                pub const VFT2_FONT_RASTER: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(1i32);
                pub const VFT2_FONT_VECTOR: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(2i32);
                pub const VFT2_FONT_TRUETYPE: VS_FIXEDFILEINFO_FILE_SUBTYPE =
                    VS_FIXEDFILEINFO_FILE_SUBTYPE(3i32);
                impl ::std::convert::From<i32> for VS_FIXEDFILEINFO_FILE_SUBTYPE {
                    fn from(value: i32) -> Self {
                        Self(value)
                    }
                }
                unsafe impl ::windows::Abi for VS_FIXEDFILEINFO_FILE_SUBTYPE {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(
                    :: std :: cmp :: PartialEq,
                    :: std :: cmp :: Eq,
                    :: std :: marker :: Copy,
                    :: std :: clone :: Clone,
                    :: std :: default :: Default,
                    :: std :: fmt :: Debug,
                )]
                #[repr(transparent)]
                pub struct VS_FIXEDFILEINFO_FILE_TYPE(pub i32);
                pub const VFT_UNKNOWN: VS_FIXEDFILEINFO_FILE_TYPE =
                    VS_FIXEDFILEINFO_FILE_TYPE(0i32);
                pub const VFT_APP: VS_FIXEDFILEINFO_FILE_TYPE = VS_FIXEDFILEINFO_FILE_TYPE(1i32);
                pub const VFT_DLL: VS_FIXEDFILEINFO_FILE_TYPE = VS_FIXEDFILEINFO_FILE_TYPE(2i32);
                pub const VFT_DRV: VS_FIXEDFILEINFO_FILE_TYPE = VS_FIXEDFILEINFO_FILE_TYPE(3i32);
                pub const VFT_FONT: VS_FIXEDFILEINFO_FILE_TYPE = VS_FIXEDFILEINFO_FILE_TYPE(4i32);
                pub const VFT_VXD: VS_FIXEDFILEINFO_FILE_TYPE = VS_FIXEDFILEINFO_FILE_TYPE(5i32);
                pub const VFT_STATIC_LIB: VS_FIXEDFILEINFO_FILE_TYPE =
                    VS_FIXEDFILEINFO_FILE_TYPE(7i32);
                impl ::std::convert::From<i32> for VS_FIXEDFILEINFO_FILE_TYPE {
                    fn from(value: i32) -> Self {
                        Self(value)
                    }
                }
                unsafe impl ::windows::Abi for VS_FIXEDFILEINFO_FILE_TYPE {
                    type Abi = Self;
                    type DefaultType = Self;
                }
            }
        }
        #[allow(
            unused_variables,
            non_upper_case_globals,
            non_snake_case,
            unused_unsafe,
            non_camel_case_types,
            dead_code,
            clippy::all
        )]
        pub mod System {
            #[allow(
                unused_variables,
                non_upper_case_globals,
                non_snake_case,
                unused_unsafe,
                non_camel_case_types,
                dead_code,
                clippy::all
            )]
            pub mod Diagnostics {
                #[allow(
                    unused_variables,
                    non_upper_case_globals,
                    non_snake_case,
                    unused_unsafe,
                    non_camel_case_types,
                    dead_code,
                    clippy::all
                )]
                pub mod Debug {
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct CONTEXT {
                        pub ContextFlags: u32,
                        pub Cpsr: u32,
                        pub Anonymous: CONTEXT_0,
                        pub Sp: u64,
                        pub Pc: u64,
                        pub V: [super::super::SystemServices::ARM64_NT_NEON128; 32],
                        pub Fpcr: u32,
                        pub Fpsr: u32,
                        pub Bcr: [u32; 8],
                        pub Bvr: [u64; 8],
                        pub Wcr: [u32; 2],
                        pub Wvr: [u64; 2],
                    }
                    impl CONTEXT {}
                    impl ::std::cmp::PartialEq for CONTEXT {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for CONTEXT {}
                    unsafe impl ::windows::Abi for CONTEXT {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub union CONTEXT_0 {
                        pub Anonymous: CONTEXT_0_0,
                        pub X: [u64; 31],
                    }
                    impl CONTEXT_0 {}
                    impl ::std::cmp::PartialEq for CONTEXT_0 {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for CONTEXT_0 {}
                    unsafe impl ::windows::Abi for CONTEXT_0 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct CONTEXT_0_0 {
                        pub X0: u64,
                        pub X1: u64,
                        pub X2: u64,
                        pub X3: u64,
                        pub X4: u64,
                        pub X5: u64,
                        pub X6: u64,
                        pub X7: u64,
                        pub X8: u64,
                        pub X9: u64,
                        pub X10: u64,
                        pub X11: u64,
                        pub X12: u64,
                        pub X13: u64,
                        pub X14: u64,
                        pub X15: u64,
                        pub X16: u64,
                        pub X17: u64,
                        pub X18: u64,
                        pub X19: u64,
                        pub X20: u64,
                        pub X21: u64,
                        pub X22: u64,
                        pub X23: u64,
                        pub X24: u64,
                        pub X25: u64,
                        pub X26: u64,
                        pub X27: u64,
                        pub X28: u64,
                        pub Fp: u64,
                        pub Lr: u64,
                    }
                    impl CONTEXT_0_0 {}
                    impl ::std::default::Default for CONTEXT_0_0 {
                        fn default() -> Self {
                            Self {
                                X0: 0,
                                X1: 0,
                                X2: 0,
                                X3: 0,
                                X4: 0,
                                X5: 0,
                                X6: 0,
                                X7: 0,
                                X8: 0,
                                X9: 0,
                                X10: 0,
                                X11: 0,
                                X12: 0,
                                X13: 0,
                                X14: 0,
                                X15: 0,
                                X16: 0,
                                X17: 0,
                                X18: 0,
                                X19: 0,
                                X20: 0,
                                X21: 0,
                                X22: 0,
                                X23: 0,
                                X24: 0,
                                X25: 0,
                                X26: 0,
                                X27: 0,
                                X28: 0,
                                Fp: 0,
                                Lr: 0,
                            }
                        }
                    }
                    impl ::std::fmt::Debug for CONTEXT_0_0 {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("_Anonymous_e__Struct")
                                .field("X0", &self.X0)
                                .field("X1", &self.X1)
                                .field("X2", &self.X2)
                                .field("X3", &self.X3)
                                .field("X4", &self.X4)
                                .field("X5", &self.X5)
                                .field("X6", &self.X6)
                                .field("X7", &self.X7)
                                .field("X8", &self.X8)
                                .field("X9", &self.X9)
                                .field("X10", &self.X10)
                                .field("X11", &self.X11)
                                .field("X12", &self.X12)
                                .field("X13", &self.X13)
                                .field("X14", &self.X14)
                                .field("X15", &self.X15)
                                .field("X16", &self.X16)
                                .field("X17", &self.X17)
                                .field("X18", &self.X18)
                                .field("X19", &self.X19)
                                .field("X20", &self.X20)
                                .field("X21", &self.X21)
                                .field("X22", &self.X22)
                                .field("X23", &self.X23)
                                .field("X24", &self.X24)
                                .field("X25", &self.X25)
                                .field("X26", &self.X26)
                                .field("X27", &self.X27)
                                .field("X28", &self.X28)
                                .field("Fp", &self.Fp)
                                .field("Lr", &self.Lr)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for CONTEXT_0_0 {
                        fn eq(&self, other: &Self) -> bool {
                            self.X0 == other.X0
                                && self.X1 == other.X1
                                && self.X2 == other.X2
                                && self.X3 == other.X3
                                && self.X4 == other.X4
                                && self.X5 == other.X5
                                && self.X6 == other.X6
                                && self.X7 == other.X7
                                && self.X8 == other.X8
                                && self.X9 == other.X9
                                && self.X10 == other.X10
                                && self.X11 == other.X11
                                && self.X12 == other.X12
                                && self.X13 == other.X13
                                && self.X14 == other.X14
                                && self.X15 == other.X15
                                && self.X16 == other.X16
                                && self.X17 == other.X17
                                && self.X18 == other.X18
                                && self.X19 == other.X19
                                && self.X20 == other.X20
                                && self.X21 == other.X21
                                && self.X22 == other.X22
                                && self.X23 == other.X23
                                && self.X24 == other.X24
                                && self.X25 == other.X25
                                && self.X26 == other.X26
                                && self.X27 == other.X27
                                && self.X28 == other.X28
                                && self.Fp == other.Fp
                                && self.Lr == other.Lr
                        }
                    }
                    impl ::std::cmp::Eq for CONTEXT_0_0 {}
                    unsafe impl ::windows::Abi for CONTEXT_0_0 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct EXCEPTION_POINTERS {
                        pub ExceptionRecord: *mut EXCEPTION_RECORD,
                        pub ContextRecord: *mut CONTEXT,
                    }
                    impl EXCEPTION_POINTERS {}
                    impl ::std::default::Default for EXCEPTION_POINTERS {
                        fn default() -> Self {
                            Self {
                                ExceptionRecord: ::std::ptr::null_mut(),
                                ContextRecord: ::std::ptr::null_mut(),
                            }
                        }
                    }
                    impl ::std::fmt::Debug for EXCEPTION_POINTERS {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("EXCEPTION_POINTERS")
                                .field("ExceptionRecord", &self.ExceptionRecord)
                                .field("ContextRecord", &self.ContextRecord)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for EXCEPTION_POINTERS {
                        fn eq(&self, other: &Self) -> bool {
                            self.ExceptionRecord == other.ExceptionRecord
                                && self.ContextRecord == other.ContextRecord
                        }
                    }
                    impl ::std::cmp::Eq for EXCEPTION_POINTERS {}
                    unsafe impl ::windows::Abi for EXCEPTION_POINTERS {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct EXCEPTION_RECORD {
                        pub ExceptionCode: super::super::super::Foundation::NTSTATUS,
                        pub ExceptionFlags: u32,
                        pub ExceptionRecord: *mut EXCEPTION_RECORD,
                        pub ExceptionAddress: *mut ::std::ffi::c_void,
                        pub NumberParameters: u32,
                        pub ExceptionInformation: [usize; 15],
                    }
                    impl EXCEPTION_RECORD {}
                    impl ::std::default::Default for EXCEPTION_RECORD {
                        fn default() -> Self {
                            Self {
                                ExceptionCode: ::std::default::Default::default(),
                                ExceptionFlags: 0,
                                ExceptionRecord: ::std::ptr::null_mut(),
                                ExceptionAddress: ::std::ptr::null_mut(),
                                NumberParameters: 0,
                                ExceptionInformation: [0; 15],
                            }
                        }
                    }
                    impl ::std::fmt::Debug for EXCEPTION_RECORD {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("EXCEPTION_RECORD")
                                .field("ExceptionCode", &self.ExceptionCode)
                                .field("ExceptionFlags", &self.ExceptionFlags)
                                .field("ExceptionRecord", &self.ExceptionRecord)
                                .field("ExceptionAddress", &self.ExceptionAddress)
                                .field("NumberParameters", &self.NumberParameters)
                                .field("ExceptionInformation", &self.ExceptionInformation)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for EXCEPTION_RECORD {
                        fn eq(&self, other: &Self) -> bool {
                            self.ExceptionCode == other.ExceptionCode
                                && self.ExceptionFlags == other.ExceptionFlags
                                && self.ExceptionRecord == other.ExceptionRecord
                                && self.ExceptionAddress == other.ExceptionAddress
                                && self.NumberParameters == other.NumberParameters
                                && self.ExceptionInformation == other.ExceptionInformation
                        }
                    }
                    impl ::std::cmp::Eq for EXCEPTION_RECORD {}
                    unsafe impl ::windows::Abi for EXCEPTION_RECORD {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct IMAGE_DATA_DIRECTORY {
                        pub VirtualAddress: u32,
                        pub Size: u32,
                    }
                    impl IMAGE_DATA_DIRECTORY {}
                    impl ::std::default::Default for IMAGE_DATA_DIRECTORY {
                        fn default() -> Self {
                            Self {
                                VirtualAddress: 0,
                                Size: 0,
                            }
                        }
                    }
                    impl ::std::fmt::Debug for IMAGE_DATA_DIRECTORY {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("IMAGE_DATA_DIRECTORY")
                                .field("VirtualAddress", &self.VirtualAddress)
                                .field("Size", &self.Size)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for IMAGE_DATA_DIRECTORY {
                        fn eq(&self, other: &Self) -> bool {
                            self.VirtualAddress == other.VirtualAddress && self.Size == other.Size
                        }
                    }
                    impl ::std::cmp::Eq for IMAGE_DATA_DIRECTORY {}
                    unsafe impl ::windows::Abi for IMAGE_DATA_DIRECTORY {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(
                        :: std :: cmp :: PartialEq,
                        :: std :: cmp :: Eq,
                        :: std :: marker :: Copy,
                        :: std :: clone :: Clone,
                        :: std :: default :: Default,
                        :: std :: fmt :: Debug,
                    )]
                    #[repr(transparent)]
                    pub struct IMAGE_DLL_CHARACTERISTICS(pub u32);
                    pub const IMAGE_DLLCHARACTERISTICS_HIGH_ENTROPY_VA: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(32u32);
                    pub const IMAGE_DLLCHARACTERISTICS_DYNAMIC_BASE: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(64u32);
                    pub const IMAGE_DLLCHARACTERISTICS_FORCE_INTEGRITY: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(128u32);
                    pub const IMAGE_DLLCHARACTERISTICS_NX_COMPAT: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(256u32);
                    pub const IMAGE_DLLCHARACTERISTICS_NO_ISOLATION: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(512u32);
                    pub const IMAGE_DLLCHARACTERISTICS_NO_SEH: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(1024u32);
                    pub const IMAGE_DLLCHARACTERISTICS_NO_BIND: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(2048u32);
                    pub const IMAGE_DLLCHARACTERISTICS_APPCONTAINER: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(4096u32);
                    pub const IMAGE_DLLCHARACTERISTICS_WDM_DRIVER: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(8192u32);
                    pub const IMAGE_DLLCHARACTERISTICS_GUARD_CF: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(16384u32);
                    pub const IMAGE_DLLCHARACTERISTICS_TERMINAL_SERVER_AWARE:
                        IMAGE_DLL_CHARACTERISTICS = IMAGE_DLL_CHARACTERISTICS(32768u32);
                    pub const IMAGE_DLLCHARACTERISTICS_EX_CET_COMPAT: IMAGE_DLL_CHARACTERISTICS =
                        IMAGE_DLL_CHARACTERISTICS(1u32);
                    impl ::std::convert::From<u32> for IMAGE_DLL_CHARACTERISTICS {
                        fn from(value: u32) -> Self {
                            Self(value)
                        }
                    }
                    unsafe impl ::windows::Abi for IMAGE_DLL_CHARACTERISTICS {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    impl ::std::ops::BitOr for IMAGE_DLL_CHARACTERISTICS {
                        type Output = Self;
                        fn bitor(self, rhs: Self) -> Self {
                            Self(self.0 | rhs.0)
                        }
                    }
                    impl ::std::ops::BitAnd for IMAGE_DLL_CHARACTERISTICS {
                        type Output = Self;
                        fn bitand(self, rhs: Self) -> Self {
                            Self(self.0 & rhs.0)
                        }
                    }
                    impl ::std::ops::BitOrAssign for IMAGE_DLL_CHARACTERISTICS {
                        fn bitor_assign(&mut self, rhs: Self) {
                            self.0.bitor_assign(rhs.0)
                        }
                    }
                    impl ::std::ops::BitAndAssign for IMAGE_DLL_CHARACTERISTICS {
                        fn bitand_assign(&mut self, rhs: Self) {
                            self.0.bitand_assign(rhs.0)
                        }
                    }
                    #[derive(
                        :: std :: cmp :: PartialEq,
                        :: std :: cmp :: Eq,
                        :: std :: marker :: Copy,
                        :: std :: clone :: Clone,
                        :: std :: default :: Default,
                        :: std :: fmt :: Debug,
                    )]
                    #[repr(transparent)]
                    pub struct IMAGE_FILE_CHARACTERISTICS(pub u32);
                    pub const IMAGE_FILE_RELOCS_STRIPPED: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(1u32);
                    pub const IMAGE_FILE_EXECUTABLE_IMAGE: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(2u32);
                    pub const IMAGE_FILE_LINE_NUMS_STRIPPED: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(4u32);
                    pub const IMAGE_FILE_LOCAL_SYMS_STRIPPED: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(8u32);
                    pub const IMAGE_FILE_AGGRESIVE_WS_TRIM: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(16u32);
                    pub const IMAGE_FILE_LARGE_ADDRESS_AWARE: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(32u32);
                    pub const IMAGE_FILE_BYTES_REVERSED_LO: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(128u32);
                    pub const IMAGE_FILE_32BIT_MACHINE: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(256u32);
                    pub const IMAGE_FILE_DEBUG_STRIPPED: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(512u32);
                    pub const IMAGE_FILE_REMOVABLE_RUN_FROM_SWAP: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(1024u32);
                    pub const IMAGE_FILE_NET_RUN_FROM_SWAP: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(2048u32);
                    pub const IMAGE_FILE_SYSTEM: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(4096u32);
                    pub const IMAGE_FILE_DLL: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(8192u32);
                    pub const IMAGE_FILE_UP_SYSTEM_ONLY: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(16384u32);
                    pub const IMAGE_FILE_BYTES_REVERSED_HI: IMAGE_FILE_CHARACTERISTICS =
                        IMAGE_FILE_CHARACTERISTICS(32768u32);
                    impl ::std::convert::From<u32> for IMAGE_FILE_CHARACTERISTICS {
                        fn from(value: u32) -> Self {
                            Self(value)
                        }
                    }
                    unsafe impl ::windows::Abi for IMAGE_FILE_CHARACTERISTICS {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    impl ::std::ops::BitOr for IMAGE_FILE_CHARACTERISTICS {
                        type Output = Self;
                        fn bitor(self, rhs: Self) -> Self {
                            Self(self.0 | rhs.0)
                        }
                    }
                    impl ::std::ops::BitAnd for IMAGE_FILE_CHARACTERISTICS {
                        type Output = Self;
                        fn bitand(self, rhs: Self) -> Self {
                            Self(self.0 & rhs.0)
                        }
                    }
                    impl ::std::ops::BitOrAssign for IMAGE_FILE_CHARACTERISTICS {
                        fn bitor_assign(&mut self, rhs: Self) {
                            self.0.bitor_assign(rhs.0)
                        }
                    }
                    impl ::std::ops::BitAndAssign for IMAGE_FILE_CHARACTERISTICS {
                        fn bitand_assign(&mut self, rhs: Self) {
                            self.0.bitand_assign(rhs.0)
                        }
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct IMAGE_FILE_HEADER {
                        pub Machine: IMAGE_FILE_MACHINE,
                        pub NumberOfSections: u16,
                        pub TimeDateStamp: u32,
                        pub PointerToSymbolTable: u32,
                        pub NumberOfSymbols: u32,
                        pub SizeOfOptionalHeader: u16,
                        pub Characteristics: IMAGE_FILE_CHARACTERISTICS,
                    }
                    impl IMAGE_FILE_HEADER {}
                    impl ::std::default::Default for IMAGE_FILE_HEADER {
                        fn default() -> Self {
                            Self {
                                Machine: ::std::default::Default::default(),
                                NumberOfSections: 0,
                                TimeDateStamp: 0,
                                PointerToSymbolTable: 0,
                                NumberOfSymbols: 0,
                                SizeOfOptionalHeader: 0,
                                Characteristics: ::std::default::Default::default(),
                            }
                        }
                    }
                    impl ::std::fmt::Debug for IMAGE_FILE_HEADER {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("IMAGE_FILE_HEADER")
                                .field("Machine", &self.Machine)
                                .field("NumberOfSections", &self.NumberOfSections)
                                .field("TimeDateStamp", &self.TimeDateStamp)
                                .field("PointerToSymbolTable", &self.PointerToSymbolTable)
                                .field("NumberOfSymbols", &self.NumberOfSymbols)
                                .field("SizeOfOptionalHeader", &self.SizeOfOptionalHeader)
                                .field("Characteristics", &self.Characteristics)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for IMAGE_FILE_HEADER {
                        fn eq(&self, other: &Self) -> bool {
                            self.Machine == other.Machine
                                && self.NumberOfSections == other.NumberOfSections
                                && self.TimeDateStamp == other.TimeDateStamp
                                && self.PointerToSymbolTable == other.PointerToSymbolTable
                                && self.NumberOfSymbols == other.NumberOfSymbols
                                && self.SizeOfOptionalHeader == other.SizeOfOptionalHeader
                                && self.Characteristics == other.Characteristics
                        }
                    }
                    impl ::std::cmp::Eq for IMAGE_FILE_HEADER {}
                    unsafe impl ::windows::Abi for IMAGE_FILE_HEADER {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(
                        :: std :: cmp :: PartialEq,
                        :: std :: cmp :: Eq,
                        :: std :: marker :: Copy,
                        :: std :: clone :: Clone,
                        :: std :: default :: Default,
                        :: std :: fmt :: Debug,
                    )]
                    #[repr(transparent)]
                    pub struct IMAGE_FILE_MACHINE(pub u16);
                    pub const IMAGE_FILE_MACHINE_AXP64: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(644u16);
                    pub const IMAGE_FILE_MACHINE_I386: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(332u16);
                    pub const IMAGE_FILE_MACHINE_IA64: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(512u16);
                    pub const IMAGE_FILE_MACHINE_AMD64: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(34404u16);
                    pub const IMAGE_FILE_MACHINE_UNKNOWN: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(0u16);
                    pub const IMAGE_FILE_MACHINE_TARGET_HOST: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(1u16);
                    pub const IMAGE_FILE_MACHINE_R3000: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(354u16);
                    pub const IMAGE_FILE_MACHINE_R4000: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(358u16);
                    pub const IMAGE_FILE_MACHINE_R10000: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(360u16);
                    pub const IMAGE_FILE_MACHINE_WCEMIPSV2: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(361u16);
                    pub const IMAGE_FILE_MACHINE_ALPHA: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(388u16);
                    pub const IMAGE_FILE_MACHINE_SH3: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(418u16);
                    pub const IMAGE_FILE_MACHINE_SH3DSP: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(419u16);
                    pub const IMAGE_FILE_MACHINE_SH3E: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(420u16);
                    pub const IMAGE_FILE_MACHINE_SH4: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(422u16);
                    pub const IMAGE_FILE_MACHINE_SH5: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(424u16);
                    pub const IMAGE_FILE_MACHINE_ARM: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(448u16);
                    pub const IMAGE_FILE_MACHINE_THUMB: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(450u16);
                    pub const IMAGE_FILE_MACHINE_ARMNT: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(452u16);
                    pub const IMAGE_FILE_MACHINE_AM33: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(467u16);
                    pub const IMAGE_FILE_MACHINE_POWERPC: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(496u16);
                    pub const IMAGE_FILE_MACHINE_POWERPCFP: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(497u16);
                    pub const IMAGE_FILE_MACHINE_MIPS16: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(614u16);
                    pub const IMAGE_FILE_MACHINE_ALPHA64: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(644u16);
                    pub const IMAGE_FILE_MACHINE_MIPSFPU: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(870u16);
                    pub const IMAGE_FILE_MACHINE_MIPSFPU16: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(1126u16);
                    pub const IMAGE_FILE_MACHINE_TRICORE: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(1312u16);
                    pub const IMAGE_FILE_MACHINE_CEF: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(3311u16);
                    pub const IMAGE_FILE_MACHINE_EBC: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(3772u16);
                    pub const IMAGE_FILE_MACHINE_M32R: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(36929u16);
                    pub const IMAGE_FILE_MACHINE_ARM64: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(43620u16);
                    pub const IMAGE_FILE_MACHINE_CEE: IMAGE_FILE_MACHINE =
                        IMAGE_FILE_MACHINE(49390u16);
                    impl ::std::convert::From<u16> for IMAGE_FILE_MACHINE {
                        fn from(value: u16) -> Self {
                            Self(value)
                        }
                    }
                    unsafe impl ::windows::Abi for IMAGE_FILE_MACHINE {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct IMAGE_OPTIONAL_HEADER32 {
                        pub Magic: IMAGE_OPTIONAL_HEADER_MAGIC,
                        pub MajorLinkerVersion: u8,
                        pub MinorLinkerVersion: u8,
                        pub SizeOfCode: u32,
                        pub SizeOfInitializedData: u32,
                        pub SizeOfUninitializedData: u32,
                        pub AddressOfEntryPoint: u32,
                        pub BaseOfCode: u32,
                        pub BaseOfData: u32,
                        pub ImageBase: u32,
                        pub SectionAlignment: u32,
                        pub FileAlignment: u32,
                        pub MajorOperatingSystemVersion: u16,
                        pub MinorOperatingSystemVersion: u16,
                        pub MajorImageVersion: u16,
                        pub MinorImageVersion: u16,
                        pub MajorSubsystemVersion: u16,
                        pub MinorSubsystemVersion: u16,
                        pub Win32VersionValue: u32,
                        pub SizeOfImage: u32,
                        pub SizeOfHeaders: u32,
                        pub CheckSum: u32,
                        pub Subsystem: IMAGE_SUBSYSTEM,
                        pub DllCharacteristics: IMAGE_DLL_CHARACTERISTICS,
                        pub SizeOfStackReserve: u32,
                        pub SizeOfStackCommit: u32,
                        pub SizeOfHeapReserve: u32,
                        pub SizeOfHeapCommit: u32,
                        pub LoaderFlags: u32,
                        pub NumberOfRvaAndSizes: u32,
                        pub DataDirectory: [IMAGE_DATA_DIRECTORY; 16],
                    }
                    impl IMAGE_OPTIONAL_HEADER32 {}
                    impl ::std::default::Default for IMAGE_OPTIONAL_HEADER32 {
                        fn default() -> Self {
                            Self {
                                Magic: ::std::default::Default::default(),
                                MajorLinkerVersion: 0,
                                MinorLinkerVersion: 0,
                                SizeOfCode: 0,
                                SizeOfInitializedData: 0,
                                SizeOfUninitializedData: 0,
                                AddressOfEntryPoint: 0,
                                BaseOfCode: 0,
                                BaseOfData: 0,
                                ImageBase: 0,
                                SectionAlignment: 0,
                                FileAlignment: 0,
                                MajorOperatingSystemVersion: 0,
                                MinorOperatingSystemVersion: 0,
                                MajorImageVersion: 0,
                                MinorImageVersion: 0,
                                MajorSubsystemVersion: 0,
                                MinorSubsystemVersion: 0,
                                Win32VersionValue: 0,
                                SizeOfImage: 0,
                                SizeOfHeaders: 0,
                                CheckSum: 0,
                                Subsystem: ::std::default::Default::default(),
                                DllCharacteristics: ::std::default::Default::default(),
                                SizeOfStackReserve: 0,
                                SizeOfStackCommit: 0,
                                SizeOfHeapReserve: 0,
                                SizeOfHeapCommit: 0,
                                LoaderFlags: 0,
                                NumberOfRvaAndSizes: 0,
                                DataDirectory: [::std::default::Default::default(); 16],
                            }
                        }
                    }
                    impl ::std::fmt::Debug for IMAGE_OPTIONAL_HEADER32 {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("IMAGE_OPTIONAL_HEADER32")
                                .field("Magic", &self.Magic)
                                .field("MajorLinkerVersion", &self.MajorLinkerVersion)
                                .field("MinorLinkerVersion", &self.MinorLinkerVersion)
                                .field("SizeOfCode", &self.SizeOfCode)
                                .field("SizeOfInitializedData", &self.SizeOfInitializedData)
                                .field("SizeOfUninitializedData", &self.SizeOfUninitializedData)
                                .field("AddressOfEntryPoint", &self.AddressOfEntryPoint)
                                .field("BaseOfCode", &self.BaseOfCode)
                                .field("BaseOfData", &self.BaseOfData)
                                .field("ImageBase", &self.ImageBase)
                                .field("SectionAlignment", &self.SectionAlignment)
                                .field("FileAlignment", &self.FileAlignment)
                                .field(
                                    "MajorOperatingSystemVersion",
                                    &self.MajorOperatingSystemVersion,
                                )
                                .field(
                                    "MinorOperatingSystemVersion",
                                    &self.MinorOperatingSystemVersion,
                                )
                                .field("MajorImageVersion", &self.MajorImageVersion)
                                .field("MinorImageVersion", &self.MinorImageVersion)
                                .field("MajorSubsystemVersion", &self.MajorSubsystemVersion)
                                .field("MinorSubsystemVersion", &self.MinorSubsystemVersion)
                                .field("Win32VersionValue", &self.Win32VersionValue)
                                .field("SizeOfImage", &self.SizeOfImage)
                                .field("SizeOfHeaders", &self.SizeOfHeaders)
                                .field("CheckSum", &self.CheckSum)
                                .field("Subsystem", &self.Subsystem)
                                .field("DllCharacteristics", &self.DllCharacteristics)
                                .field("SizeOfStackReserve", &self.SizeOfStackReserve)
                                .field("SizeOfStackCommit", &self.SizeOfStackCommit)
                                .field("SizeOfHeapReserve", &self.SizeOfHeapReserve)
                                .field("SizeOfHeapCommit", &self.SizeOfHeapCommit)
                                .field("LoaderFlags", &self.LoaderFlags)
                                .field("NumberOfRvaAndSizes", &self.NumberOfRvaAndSizes)
                                .field("DataDirectory", &self.DataDirectory)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for IMAGE_OPTIONAL_HEADER32 {
                        fn eq(&self, other: &Self) -> bool {
                            self.Magic == other.Magic
                                && self.MajorLinkerVersion == other.MajorLinkerVersion
                                && self.MinorLinkerVersion == other.MinorLinkerVersion
                                && self.SizeOfCode == other.SizeOfCode
                                && self.SizeOfInitializedData == other.SizeOfInitializedData
                                && self.SizeOfUninitializedData == other.SizeOfUninitializedData
                                && self.AddressOfEntryPoint == other.AddressOfEntryPoint
                                && self.BaseOfCode == other.BaseOfCode
                                && self.BaseOfData == other.BaseOfData
                                && self.ImageBase == other.ImageBase
                                && self.SectionAlignment == other.SectionAlignment
                                && self.FileAlignment == other.FileAlignment
                                && self.MajorOperatingSystemVersion
                                    == other.MajorOperatingSystemVersion
                                && self.MinorOperatingSystemVersion
                                    == other.MinorOperatingSystemVersion
                                && self.MajorImageVersion == other.MajorImageVersion
                                && self.MinorImageVersion == other.MinorImageVersion
                                && self.MajorSubsystemVersion == other.MajorSubsystemVersion
                                && self.MinorSubsystemVersion == other.MinorSubsystemVersion
                                && self.Win32VersionValue == other.Win32VersionValue
                                && self.SizeOfImage == other.SizeOfImage
                                && self.SizeOfHeaders == other.SizeOfHeaders
                                && self.CheckSum == other.CheckSum
                                && self.Subsystem == other.Subsystem
                                && self.DllCharacteristics == other.DllCharacteristics
                                && self.SizeOfStackReserve == other.SizeOfStackReserve
                                && self.SizeOfStackCommit == other.SizeOfStackCommit
                                && self.SizeOfHeapReserve == other.SizeOfHeapReserve
                                && self.SizeOfHeapCommit == other.SizeOfHeapCommit
                                && self.LoaderFlags == other.LoaderFlags
                                && self.NumberOfRvaAndSizes == other.NumberOfRvaAndSizes
                                && self.DataDirectory == other.DataDirectory
                        }
                    }
                    impl ::std::cmp::Eq for IMAGE_OPTIONAL_HEADER32 {}
                    unsafe impl ::windows::Abi for IMAGE_OPTIONAL_HEADER32 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(
                        :: std :: cmp :: PartialEq,
                        :: std :: cmp :: Eq,
                        :: std :: marker :: Copy,
                        :: std :: clone :: Clone,
                        :: std :: default :: Default,
                        :: std :: fmt :: Debug,
                    )]
                    #[repr(transparent)]
                    pub struct IMAGE_OPTIONAL_HEADER_MAGIC(pub u32);
                    pub const IMAGE_NT_OPTIONAL_HDR_MAGIC: IMAGE_OPTIONAL_HEADER_MAGIC =
                        IMAGE_OPTIONAL_HEADER_MAGIC(523u32);
                    pub const IMAGE_NT_OPTIONAL_HDR32_MAGIC: IMAGE_OPTIONAL_HEADER_MAGIC =
                        IMAGE_OPTIONAL_HEADER_MAGIC(267u32);
                    pub const IMAGE_NT_OPTIONAL_HDR64_MAGIC: IMAGE_OPTIONAL_HEADER_MAGIC =
                        IMAGE_OPTIONAL_HEADER_MAGIC(523u32);
                    pub const IMAGE_ROM_OPTIONAL_HDR_MAGIC: IMAGE_OPTIONAL_HEADER_MAGIC =
                        IMAGE_OPTIONAL_HEADER_MAGIC(263u32);
                    impl ::std::convert::From<u32> for IMAGE_OPTIONAL_HEADER_MAGIC {
                        fn from(value: u32) -> Self {
                            Self(value)
                        }
                    }
                    unsafe impl ::windows::Abi for IMAGE_OPTIONAL_HEADER_MAGIC {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    impl ::std::ops::BitOr for IMAGE_OPTIONAL_HEADER_MAGIC {
                        type Output = Self;
                        fn bitor(self, rhs: Self) -> Self {
                            Self(self.0 | rhs.0)
                        }
                    }
                    impl ::std::ops::BitAnd for IMAGE_OPTIONAL_HEADER_MAGIC {
                        type Output = Self;
                        fn bitand(self, rhs: Self) -> Self {
                            Self(self.0 & rhs.0)
                        }
                    }
                    impl ::std::ops::BitOrAssign for IMAGE_OPTIONAL_HEADER_MAGIC {
                        fn bitor_assign(&mut self, rhs: Self) {
                            self.0.bitor_assign(rhs.0)
                        }
                    }
                    impl ::std::ops::BitAndAssign for IMAGE_OPTIONAL_HEADER_MAGIC {
                        fn bitand_assign(&mut self, rhs: Self) {
                            self.0.bitand_assign(rhs.0)
                        }
                    }
                    #[derive(
                        :: std :: cmp :: PartialEq,
                        :: std :: cmp :: Eq,
                        :: std :: marker :: Copy,
                        :: std :: clone :: Clone,
                        :: std :: default :: Default,
                        :: std :: fmt :: Debug,
                    )]
                    #[repr(transparent)]
                    pub struct IMAGE_SECTION_CHARACTERISTICS(pub u32);
                    pub const IMAGE_SCN_TYPE_NO_PAD: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(8u32);
                    pub const IMAGE_SCN_CNT_CODE: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(32u32);
                    pub const IMAGE_SCN_CNT_INITIALIZED_DATA: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(64u32);
                    pub const IMAGE_SCN_CNT_UNINITIALIZED_DATA: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(128u32);
                    pub const IMAGE_SCN_LNK_OTHER: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(256u32);
                    pub const IMAGE_SCN_LNK_INFO: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(512u32);
                    pub const IMAGE_SCN_LNK_REMOVE: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(2048u32);
                    pub const IMAGE_SCN_LNK_COMDAT: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(4096u32);
                    pub const IMAGE_SCN_NO_DEFER_SPEC_EXC: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(16384u32);
                    pub const IMAGE_SCN_GPREL: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(32768u32);
                    pub const IMAGE_SCN_MEM_FARDATA: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(32768u32);
                    pub const IMAGE_SCN_MEM_PURGEABLE: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(131072u32);
                    pub const IMAGE_SCN_MEM_16BIT: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(131072u32);
                    pub const IMAGE_SCN_MEM_LOCKED: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(262144u32);
                    pub const IMAGE_SCN_MEM_PRELOAD: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(524288u32);
                    pub const IMAGE_SCN_ALIGN_1BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(1048576u32);
                    pub const IMAGE_SCN_ALIGN_2BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(2097152u32);
                    pub const IMAGE_SCN_ALIGN_4BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(3145728u32);
                    pub const IMAGE_SCN_ALIGN_8BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(4194304u32);
                    pub const IMAGE_SCN_ALIGN_16BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(5242880u32);
                    pub const IMAGE_SCN_ALIGN_32BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(6291456u32);
                    pub const IMAGE_SCN_ALIGN_64BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(7340032u32);
                    pub const IMAGE_SCN_ALIGN_128BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(8388608u32);
                    pub const IMAGE_SCN_ALIGN_256BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(9437184u32);
                    pub const IMAGE_SCN_ALIGN_512BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(10485760u32);
                    pub const IMAGE_SCN_ALIGN_1024BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(11534336u32);
                    pub const IMAGE_SCN_ALIGN_2048BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(12582912u32);
                    pub const IMAGE_SCN_ALIGN_4096BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(13631488u32);
                    pub const IMAGE_SCN_ALIGN_8192BYTES: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(14680064u32);
                    pub const IMAGE_SCN_ALIGN_MASK: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(15728640u32);
                    pub const IMAGE_SCN_LNK_NRELOC_OVFL: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(16777216u32);
                    pub const IMAGE_SCN_MEM_DISCARDABLE: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(33554432u32);
                    pub const IMAGE_SCN_MEM_NOT_CACHED: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(67108864u32);
                    pub const IMAGE_SCN_MEM_NOT_PAGED: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(134217728u32);
                    pub const IMAGE_SCN_MEM_SHARED: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(268435456u32);
                    pub const IMAGE_SCN_MEM_EXECUTE: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(536870912u32);
                    pub const IMAGE_SCN_MEM_READ: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(1073741824u32);
                    pub const IMAGE_SCN_MEM_WRITE: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(2147483648u32);
                    pub const IMAGE_SCN_SCALE_INDEX: IMAGE_SECTION_CHARACTERISTICS =
                        IMAGE_SECTION_CHARACTERISTICS(1u32);
                    impl ::std::convert::From<u32> for IMAGE_SECTION_CHARACTERISTICS {
                        fn from(value: u32) -> Self {
                            Self(value)
                        }
                    }
                    unsafe impl ::windows::Abi for IMAGE_SECTION_CHARACTERISTICS {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    impl ::std::ops::BitOr for IMAGE_SECTION_CHARACTERISTICS {
                        type Output = Self;
                        fn bitor(self, rhs: Self) -> Self {
                            Self(self.0 | rhs.0)
                        }
                    }
                    impl ::std::ops::BitAnd for IMAGE_SECTION_CHARACTERISTICS {
                        type Output = Self;
                        fn bitand(self, rhs: Self) -> Self {
                            Self(self.0 & rhs.0)
                        }
                    }
                    impl ::std::ops::BitOrAssign for IMAGE_SECTION_CHARACTERISTICS {
                        fn bitor_assign(&mut self, rhs: Self) {
                            self.0.bitor_assign(rhs.0)
                        }
                    }
                    impl ::std::ops::BitAndAssign for IMAGE_SECTION_CHARACTERISTICS {
                        fn bitand_assign(&mut self, rhs: Self) {
                            self.0.bitand_assign(rhs.0)
                        }
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct IMAGE_SECTION_HEADER {
                        pub Name: [u8; 8],
                        pub Misc: IMAGE_SECTION_HEADER_0,
                        pub VirtualAddress: u32,
                        pub SizeOfRawData: u32,
                        pub PointerToRawData: u32,
                        pub PointerToRelocations: u32,
                        pub PointerToLinenumbers: u32,
                        pub NumberOfRelocations: u16,
                        pub NumberOfLinenumbers: u16,
                        pub Characteristics: IMAGE_SECTION_CHARACTERISTICS,
                    }
                    impl IMAGE_SECTION_HEADER {}
                    impl ::std::cmp::PartialEq for IMAGE_SECTION_HEADER {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for IMAGE_SECTION_HEADER {}
                    unsafe impl ::windows::Abi for IMAGE_SECTION_HEADER {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub union IMAGE_SECTION_HEADER_0 {
                        pub PhysicalAddress: u32,
                        pub VirtualSize: u32,
                    }
                    impl IMAGE_SECTION_HEADER_0 {}
                    impl ::std::cmp::PartialEq for IMAGE_SECTION_HEADER_0 {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for IMAGE_SECTION_HEADER_0 {}
                    unsafe impl ::windows::Abi for IMAGE_SECTION_HEADER_0 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(
                        :: std :: cmp :: PartialEq,
                        :: std :: cmp :: Eq,
                        :: std :: marker :: Copy,
                        :: std :: clone :: Clone,
                        :: std :: default :: Default,
                        :: std :: fmt :: Debug,
                    )]
                    #[repr(transparent)]
                    pub struct IMAGE_SUBSYSTEM(pub u32);
                    pub const IMAGE_SUBSYSTEM_UNKNOWN: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(0u32);
                    pub const IMAGE_SUBSYSTEM_NATIVE: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(1u32);
                    pub const IMAGE_SUBSYSTEM_WINDOWS_GUI: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(2u32);
                    pub const IMAGE_SUBSYSTEM_WINDOWS_CUI: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(3u32);
                    pub const IMAGE_SUBSYSTEM_OS2_CUI: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(5u32);
                    pub const IMAGE_SUBSYSTEM_POSIX_CUI: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(7u32);
                    pub const IMAGE_SUBSYSTEM_NATIVE_WINDOWS: IMAGE_SUBSYSTEM =
                        IMAGE_SUBSYSTEM(8u32);
                    pub const IMAGE_SUBSYSTEM_WINDOWS_CE_GUI: IMAGE_SUBSYSTEM =
                        IMAGE_SUBSYSTEM(9u32);
                    pub const IMAGE_SUBSYSTEM_EFI_APPLICATION: IMAGE_SUBSYSTEM =
                        IMAGE_SUBSYSTEM(10u32);
                    pub const IMAGE_SUBSYSTEM_EFI_BOOT_SERVICE_DRIVER: IMAGE_SUBSYSTEM =
                        IMAGE_SUBSYSTEM(11u32);
                    pub const IMAGE_SUBSYSTEM_EFI_RUNTIME_DRIVER: IMAGE_SUBSYSTEM =
                        IMAGE_SUBSYSTEM(12u32);
                    pub const IMAGE_SUBSYSTEM_EFI_ROM: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(13u32);
                    pub const IMAGE_SUBSYSTEM_XBOX: IMAGE_SUBSYSTEM = IMAGE_SUBSYSTEM(14u32);
                    pub const IMAGE_SUBSYSTEM_WINDOWS_BOOT_APPLICATION: IMAGE_SUBSYSTEM =
                        IMAGE_SUBSYSTEM(16u32);
                    pub const IMAGE_SUBSYSTEM_XBOX_CODE_CATALOG: IMAGE_SUBSYSTEM =
                        IMAGE_SUBSYSTEM(17u32);
                    impl ::std::convert::From<u32> for IMAGE_SUBSYSTEM {
                        fn from(value: u32) -> Self {
                            Self(value)
                        }
                    }
                    unsafe impl ::windows::Abi for IMAGE_SUBSYSTEM {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    impl ::std::ops::BitOr for IMAGE_SUBSYSTEM {
                        type Output = Self;
                        fn bitor(self, rhs: Self) -> Self {
                            Self(self.0 | rhs.0)
                        }
                    }
                    impl ::std::ops::BitAnd for IMAGE_SUBSYSTEM {
                        type Output = Self;
                        fn bitand(self, rhs: Self) -> Self {
                            Self(self.0 & rhs.0)
                        }
                    }
                    impl ::std::ops::BitOrAssign for IMAGE_SUBSYSTEM {
                        fn bitor_assign(&mut self, rhs: Self) {
                            self.0.bitor_assign(rhs.0)
                        }
                    }
                    impl ::std::ops::BitAndAssign for IMAGE_SUBSYSTEM {
                        fn bitand_assign(&mut self, rhs: Self) {
                            self.0.bitand_assign(rhs.0)
                        }
                    }
                    impl ::std::clone::Clone for MINIDUMP_CALLBACK_INFORMATION {
                        fn clone(&self) -> Self {
                            unimplemented!()
                        }
                    }
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_CALLBACK_INFORMATION {
                        pub CallbackRoutine: ::std::option::Option<MINIDUMP_CALLBACK_ROUTINE>,
                        pub CallbackParam: *mut ::std::ffi::c_void,
                    }
                    impl MINIDUMP_CALLBACK_INFORMATION {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_INFORMATION {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_INFORMATION {}
                    #[repr(C, packed(4))]
                    #[doc(hidden)]
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    pub struct MINIDUMP_CALLBACK_INFORMATION_abi {
                        pub CallbackRoutine: ::windows::RawPtr,
                        pub CallbackParam: *mut ::std::ffi::c_void,
                    }
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_INFORMATION {
                        type Abi = MINIDUMP_CALLBACK_INFORMATION_abi;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_CALLBACK_INPUT {
                        pub ProcessId: u32,
                        pub ProcessHandle: super::super::super::Foundation::HANDLE,
                        pub CallbackType: u32,
                        pub Anonymous: MINIDUMP_CALLBACK_INPUT_0,
                    }
                    impl MINIDUMP_CALLBACK_INPUT {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_INPUT {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_INPUT {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_INPUT {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub union MINIDUMP_CALLBACK_INPUT_0 {
                        pub Status: ::windows::HRESULT,
                        pub Thread: MINIDUMP_THREAD_CALLBACK,
                        pub ThreadEx: MINIDUMP_THREAD_EX_CALLBACK,
                        pub Module: MINIDUMP_MODULE_CALLBACK,
                        pub IncludeThread: MINIDUMP_INCLUDE_THREAD_CALLBACK,
                        pub IncludeModule: MINIDUMP_INCLUDE_MODULE_CALLBACK,
                        pub Io: MINIDUMP_IO_CALLBACK,
                        pub ReadMemoryFailure: MINIDUMP_READ_MEMORY_FAILURE_CALLBACK,
                        pub SecondaryFlags: u32,
                        pub VmQuery: MINIDUMP_VM_QUERY_CALLBACK,
                        pub VmPreRead: MINIDUMP_VM_PRE_READ_CALLBACK,
                        pub VmPostRead: MINIDUMP_VM_POST_READ_CALLBACK,
                    }
                    impl MINIDUMP_CALLBACK_INPUT_0 {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_INPUT_0 {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_INPUT_0 {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_INPUT_0 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_CALLBACK_OUTPUT {
                        pub Anonymous: MINIDUMP_CALLBACK_OUTPUT_0,
                    }
                    impl MINIDUMP_CALLBACK_OUTPUT {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_OUTPUT {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_OUTPUT {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_OUTPUT {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub union MINIDUMP_CALLBACK_OUTPUT_0 {
                        pub ModuleWriteFlags: u32,
                        pub ThreadWriteFlags: u32,
                        pub SecondaryFlags: u32,
                        pub Anonymous1: MINIDUMP_CALLBACK_OUTPUT_0_0,
                        pub Anonymous2: MINIDUMP_CALLBACK_OUTPUT_0_1,
                        pub Handle: super::super::super::Foundation::HANDLE,
                        pub Anonymous3: MINIDUMP_CALLBACK_OUTPUT_0_2,
                        pub Anonymous4: MINIDUMP_CALLBACK_OUTPUT_0_3,
                        pub Anonymous5: MINIDUMP_CALLBACK_OUTPUT_0_4,
                        pub Status: ::windows::HRESULT,
                    }
                    impl MINIDUMP_CALLBACK_OUTPUT_0 {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_OUTPUT_0 {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_OUTPUT_0 {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_OUTPUT_0 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_CALLBACK_OUTPUT_0_0 {
                        pub MemoryBase: u64,
                        pub MemorySize: u32,
                    }
                    impl MINIDUMP_CALLBACK_OUTPUT_0_0 {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_OUTPUT_0_0 {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_OUTPUT_0_0 {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_OUTPUT_0_0 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_CALLBACK_OUTPUT_0_1 {
                        pub CheckCancel: super::super::super::Foundation::BOOL,
                        pub Cancel: super::super::super::Foundation::BOOL,
                    }
                    impl MINIDUMP_CALLBACK_OUTPUT_0_1 {}
                    impl ::std::default::Default for MINIDUMP_CALLBACK_OUTPUT_0_1 {
                        fn default() -> Self {
                            Self {
                                CheckCancel: ::std::default::Default::default(),
                                Cancel: ::std::default::Default::default(),
                            }
                        }
                    }
                    impl ::std::fmt::Debug for MINIDUMP_CALLBACK_OUTPUT_0_1 {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("_Anonymous2_e__Struct")
                                .field("CheckCancel", &self.CheckCancel)
                                .field("Cancel", &self.Cancel)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_OUTPUT_0_1 {
                        fn eq(&self, other: &Self) -> bool {
                            self.CheckCancel == other.CheckCancel && self.Cancel == other.Cancel
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_OUTPUT_0_1 {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_OUTPUT_0_1 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_CALLBACK_OUTPUT_0_2 {
                        pub VmRegion: MINIDUMP_MEMORY_INFO,
                        pub Continue: super::super::super::Foundation::BOOL,
                    }
                    impl MINIDUMP_CALLBACK_OUTPUT_0_2 {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_OUTPUT_0_2 {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_OUTPUT_0_2 {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_OUTPUT_0_2 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_CALLBACK_OUTPUT_0_3 {
                        pub VmQueryStatus: ::windows::HRESULT,
                        pub VmQueryResult: MINIDUMP_MEMORY_INFO,
                    }
                    impl MINIDUMP_CALLBACK_OUTPUT_0_3 {}
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_OUTPUT_0_3 {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_OUTPUT_0_3 {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_OUTPUT_0_3 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_CALLBACK_OUTPUT_0_4 {
                        pub VmReadStatus: ::windows::HRESULT,
                        pub VmReadBytesCompleted: u32,
                    }
                    impl MINIDUMP_CALLBACK_OUTPUT_0_4 {}
                    impl ::std::default::Default for MINIDUMP_CALLBACK_OUTPUT_0_4 {
                        fn default() -> Self {
                            Self {
                                VmReadStatus: ::std::default::Default::default(),
                                VmReadBytesCompleted: 0,
                            }
                        }
                    }
                    impl ::std::fmt::Debug for MINIDUMP_CALLBACK_OUTPUT_0_4 {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("_Anonymous5_e__Struct")
                                .field("VmReadStatus", &self.VmReadStatus)
                                .field("VmReadBytesCompleted", &self.VmReadBytesCompleted)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for MINIDUMP_CALLBACK_OUTPUT_0_4 {
                        fn eq(&self, other: &Self) -> bool {
                            self.VmReadStatus == other.VmReadStatus
                                && self.VmReadBytesCompleted == other.VmReadBytesCompleted
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_CALLBACK_OUTPUT_0_4 {}
                    unsafe impl ::windows::Abi for MINIDUMP_CALLBACK_OUTPUT_0_4 {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    pub type MINIDUMP_CALLBACK_ROUTINE =
                        unsafe extern "system" fn(
                            callbackparam: *mut ::std::ffi::c_void,
                            callbackinput: *mut MINIDUMP_CALLBACK_INPUT,
                            callbackoutput: *mut MINIDUMP_CALLBACK_OUTPUT,
                        )
                            -> super::super::super::Foundation::BOOL;
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_EXCEPTION_INFORMATION {
                        pub ThreadId: u32,
                        pub ExceptionPointers: *mut EXCEPTION_POINTERS,
                        pub ClientPointers: super::super::super::Foundation::BOOL,
                    }
                    impl MINIDUMP_EXCEPTION_INFORMATION {}
                    impl ::std::cmp::PartialEq for MINIDUMP_EXCEPTION_INFORMATION {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_EXCEPTION_INFORMATION {}
                    unsafe impl ::windows::Abi for MINIDUMP_EXCEPTION_INFORMATION {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_INCLUDE_MODULE_CALLBACK {
                        pub BaseOfImage: u64,
                    }
                    impl MINIDUMP_INCLUDE_MODULE_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_INCLUDE_MODULE_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_INCLUDE_MODULE_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_INCLUDE_MODULE_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_INCLUDE_THREAD_CALLBACK {
                        pub ThreadId: u32,
                    }
                    impl MINIDUMP_INCLUDE_THREAD_CALLBACK {}
                    impl ::std::default::Default for MINIDUMP_INCLUDE_THREAD_CALLBACK {
                        fn default() -> Self {
                            Self { ThreadId: 0 }
                        }
                    }
                    impl ::std::fmt::Debug for MINIDUMP_INCLUDE_THREAD_CALLBACK {
                        fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                            fmt.debug_struct("MINIDUMP_INCLUDE_THREAD_CALLBACK")
                                .field("ThreadId", &self.ThreadId)
                                .finish()
                        }
                    }
                    impl ::std::cmp::PartialEq for MINIDUMP_INCLUDE_THREAD_CALLBACK {
                        fn eq(&self, other: &Self) -> bool {
                            self.ThreadId == other.ThreadId
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_INCLUDE_THREAD_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_INCLUDE_THREAD_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_IO_CALLBACK {
                        pub Handle: super::super::super::Foundation::HANDLE,
                        pub Offset: u64,
                        pub Buffer: *mut ::std::ffi::c_void,
                        pub BufferBytes: u32,
                    }
                    impl MINIDUMP_IO_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_IO_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_IO_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_IO_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_MEMORY_INFO {
                        pub BaseAddress: u64,
                        pub AllocationBase: u64,
                        pub AllocationProtect: u32,
                        pub __alignment1: u32,
                        pub RegionSize: u64,
                        pub State: super::super::Memory::VIRTUAL_ALLOCATION_TYPE,
                        pub Protect: u32,
                        pub Type: u32,
                        pub __alignment2: u32,
                    }
                    impl MINIDUMP_MEMORY_INFO {}
                    impl ::std::cmp::PartialEq for MINIDUMP_MEMORY_INFO {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_MEMORY_INFO {}
                    unsafe impl ::windows::Abi for MINIDUMP_MEMORY_INFO {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_MODULE_CALLBACK {
                        pub FullPath: super::super::super::Foundation::PWSTR,
                        pub BaseOfImage: u64,
                        pub SizeOfImage: u32,
                        pub CheckSum: u32,
                        pub TimeDateStamp: u32,
                        pub VersionInfo: super::super::super::Storage::FileSystem::VS_FIXEDFILEINFO,
                        pub CvRecord: *mut ::std::ffi::c_void,
                        pub SizeOfCvRecord: u32,
                        pub MiscRecord: *mut ::std::ffi::c_void,
                        pub SizeOfMiscRecord: u32,
                    }
                    impl MINIDUMP_MODULE_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_MODULE_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_MODULE_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_MODULE_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_READ_MEMORY_FAILURE_CALLBACK {
                        pub Offset: u64,
                        pub Bytes: u32,
                        pub FailureStatus: ::windows::HRESULT,
                    }
                    impl MINIDUMP_READ_MEMORY_FAILURE_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_READ_MEMORY_FAILURE_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_READ_MEMORY_FAILURE_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_READ_MEMORY_FAILURE_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_THREAD_CALLBACK {
                        pub ThreadId: u32,
                        pub ThreadHandle: super::super::super::Foundation::HANDLE,
                        pub Pad: u32,
                        pub Context: CONTEXT,
                        pub SizeOfContext: u32,
                        pub StackBase: u64,
                        pub StackEnd: u64,
                    }
                    impl MINIDUMP_THREAD_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_THREAD_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_THREAD_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_THREAD_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C)]
                    pub struct MINIDUMP_THREAD_EX_CALLBACK {
                        pub ThreadId: u32,
                        pub ThreadHandle: super::super::super::Foundation::HANDLE,
                        pub Pad: u32,
                        pub Context: CONTEXT,
                        pub SizeOfContext: u32,
                        pub StackBase: u64,
                        pub StackEnd: u64,
                        pub BackingStoreBase: u64,
                        pub BackingStoreEnd: u64,
                    }
                    impl MINIDUMP_THREAD_EX_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_THREAD_EX_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_THREAD_EX_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_THREAD_EX_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_USER_STREAM {
                        pub Type: u32,
                        pub BufferSize: u32,
                        pub Buffer: *mut ::std::ffi::c_void,
                    }
                    impl MINIDUMP_USER_STREAM {}
                    impl ::std::cmp::PartialEq for MINIDUMP_USER_STREAM {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_USER_STREAM {}
                    unsafe impl ::windows::Abi for MINIDUMP_USER_STREAM {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_USER_STREAM_INFORMATION {
                        pub UserStreamCount: u32,
                        pub UserStreamArray: *mut MINIDUMP_USER_STREAM,
                    }
                    impl MINIDUMP_USER_STREAM_INFORMATION {}
                    impl ::std::cmp::PartialEq for MINIDUMP_USER_STREAM_INFORMATION {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_USER_STREAM_INFORMATION {}
                    unsafe impl ::windows::Abi for MINIDUMP_USER_STREAM_INFORMATION {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_VM_POST_READ_CALLBACK {
                        pub Offset: u64,
                        pub Buffer: *mut ::std::ffi::c_void,
                        pub Size: u32,
                        pub Completed: u32,
                        pub Status: ::windows::HRESULT,
                    }
                    impl MINIDUMP_VM_POST_READ_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_VM_POST_READ_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_VM_POST_READ_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_VM_POST_READ_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_VM_PRE_READ_CALLBACK {
                        pub Offset: u64,
                        pub Buffer: *mut ::std::ffi::c_void,
                        pub Size: u32,
                    }
                    impl MINIDUMP_VM_PRE_READ_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_VM_PRE_READ_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_VM_PRE_READ_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_VM_PRE_READ_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                    #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                    #[repr(C, packed(4))]
                    pub struct MINIDUMP_VM_QUERY_CALLBACK {
                        pub Offset: u64,
                    }
                    impl MINIDUMP_VM_QUERY_CALLBACK {}
                    impl ::std::cmp::PartialEq for MINIDUMP_VM_QUERY_CALLBACK {
                        fn eq(&self, _other: &Self) -> bool {
                            unimplemented!()
                        }
                    }
                    impl ::std::cmp::Eq for MINIDUMP_VM_QUERY_CALLBACK {}
                    unsafe impl ::windows::Abi for MINIDUMP_VM_QUERY_CALLBACK {
                        type Abi = Self;
                        type DefaultType = Self;
                    }
                }
            }
            #[allow(
                unused_variables,
                non_upper_case_globals,
                non_snake_case,
                unused_unsafe,
                non_camel_case_types,
                dead_code,
                clippy::all
            )]
            pub mod Kernel {
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct LIST_ENTRY {
                    pub Flink: *mut LIST_ENTRY,
                    pub Blink: *mut LIST_ENTRY,
                }
                impl LIST_ENTRY {}
                impl ::std::default::Default for LIST_ENTRY {
                    fn default() -> Self {
                        Self {
                            Flink: ::std::ptr::null_mut(),
                            Blink: ::std::ptr::null_mut(),
                        }
                    }
                }
                impl ::std::fmt::Debug for LIST_ENTRY {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("LIST_ENTRY")
                            .field("Flink", &self.Flink)
                            .field("Blink", &self.Blink)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for LIST_ENTRY {
                    fn eq(&self, other: &Self) -> bool {
                        self.Flink == other.Flink && self.Blink == other.Blink
                    }
                }
                impl ::std::cmp::Eq for LIST_ENTRY {}
                unsafe impl ::windows::Abi for LIST_ENTRY {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct UNICODE_STRING {
                    pub Length: u16,
                    pub MaximumLength: u16,
                    pub Buffer: super::super::Foundation::PWSTR,
                }
                impl UNICODE_STRING {}
                impl ::std::default::Default for UNICODE_STRING {
                    fn default() -> Self {
                        Self {
                            Length: 0,
                            MaximumLength: 0,
                            Buffer: ::std::default::Default::default(),
                        }
                    }
                }
                impl ::std::fmt::Debug for UNICODE_STRING {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("UNICODE_STRING")
                            .field("Length", &self.Length)
                            .field("MaximumLength", &self.MaximumLength)
                            .field("Buffer", &self.Buffer)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for UNICODE_STRING {
                    fn eq(&self, other: &Self) -> bool {
                        self.Length == other.Length
                            && self.MaximumLength == other.MaximumLength
                            && self.Buffer == other.Buffer
                    }
                }
                impl ::std::cmp::Eq for UNICODE_STRING {}
                unsafe impl ::windows::Abi for UNICODE_STRING {
                    type Abi = Self;
                    type DefaultType = Self;
                }
            }
            #[allow(
                unused_variables,
                non_upper_case_globals,
                non_snake_case,
                unused_unsafe,
                non_camel_case_types,
                dead_code,
                clippy::all
            )]
            pub mod Memory {
                #[derive(
                    :: std :: cmp :: PartialEq,
                    :: std :: cmp :: Eq,
                    :: std :: marker :: Copy,
                    :: std :: clone :: Clone,
                    :: std :: default :: Default,
                    :: std :: fmt :: Debug,
                )]
                #[repr(transparent)]
                pub struct PAGE_PROTECTION_FLAGS(pub u32);
                pub const PAGE_NOACCESS: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(1u32);
                pub const PAGE_READONLY: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(2u32);
                pub const PAGE_READWRITE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(4u32);
                pub const PAGE_WRITECOPY: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(8u32);
                pub const PAGE_EXECUTE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(16u32);
                pub const PAGE_EXECUTE_READ: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(32u32);
                pub const PAGE_EXECUTE_READWRITE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(64u32);
                pub const PAGE_EXECUTE_WRITECOPY: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(128u32);
                pub const PAGE_GUARD: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(256u32);
                pub const PAGE_NOCACHE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(512u32);
                pub const PAGE_WRITECOMBINE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(1024u32);
                pub const PAGE_GRAPHICS_NOACCESS: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(2048u32);
                pub const PAGE_GRAPHICS_READONLY: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(4096u32);
                pub const PAGE_GRAPHICS_READWRITE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(8192u32);
                pub const PAGE_GRAPHICS_EXECUTE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(16384u32);
                pub const PAGE_GRAPHICS_EXECUTE_READ: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(32768u32);
                pub const PAGE_GRAPHICS_EXECUTE_READWRITE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(65536u32);
                pub const PAGE_GRAPHICS_COHERENT: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(131072u32);
                pub const PAGE_GRAPHICS_NOCACHE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(262144u32);
                pub const PAGE_ENCLAVE_THREAD_CONTROL: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(2147483648u32);
                pub const PAGE_REVERT_TO_FILE_MAP: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(2147483648u32);
                pub const PAGE_TARGETS_NO_UPDATE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(1073741824u32);
                pub const PAGE_TARGETS_INVALID: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(1073741824u32);
                pub const PAGE_ENCLAVE_UNVALIDATED: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(536870912u32);
                pub const PAGE_ENCLAVE_MASK: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(268435456u32);
                pub const PAGE_ENCLAVE_DECOMMIT: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(268435456u32);
                pub const PAGE_ENCLAVE_SS_FIRST: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(268435457u32);
                pub const PAGE_ENCLAVE_SS_REST: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(268435458u32);
                pub const SEC_PARTITION_OWNER_HANDLE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(262144u32);
                pub const SEC_64K_PAGES: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(524288u32);
                pub const SEC_FILE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(8388608u32);
                pub const SEC_IMAGE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(16777216u32);
                pub const SEC_PROTECTED_IMAGE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(33554432u32);
                pub const SEC_RESERVE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(67108864u32);
                pub const SEC_COMMIT: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(134217728u32);
                pub const SEC_NOCACHE: PAGE_PROTECTION_FLAGS = PAGE_PROTECTION_FLAGS(268435456u32);
                pub const SEC_WRITECOMBINE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(1073741824u32);
                pub const SEC_LARGE_PAGES: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(2147483648u32);
                pub const SEC_IMAGE_NO_EXECUTE: PAGE_PROTECTION_FLAGS =
                    PAGE_PROTECTION_FLAGS(285212672u32);
                impl ::std::convert::From<u32> for PAGE_PROTECTION_FLAGS {
                    fn from(value: u32) -> Self {
                        Self(value)
                    }
                }
                unsafe impl ::windows::Abi for PAGE_PROTECTION_FLAGS {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                impl ::std::ops::BitOr for PAGE_PROTECTION_FLAGS {
                    type Output = Self;
                    fn bitor(self, rhs: Self) -> Self {
                        Self(self.0 | rhs.0)
                    }
                }
                impl ::std::ops::BitAnd for PAGE_PROTECTION_FLAGS {
                    type Output = Self;
                    fn bitand(self, rhs: Self) -> Self {
                        Self(self.0 & rhs.0)
                    }
                }
                impl ::std::ops::BitOrAssign for PAGE_PROTECTION_FLAGS {
                    fn bitor_assign(&mut self, rhs: Self) {
                        self.0.bitor_assign(rhs.0)
                    }
                }
                impl ::std::ops::BitAndAssign for PAGE_PROTECTION_FLAGS {
                    fn bitand_assign(&mut self, rhs: Self) {
                        self.0.bitand_assign(rhs.0)
                    }
                }
                #[derive(
                    :: std :: cmp :: PartialEq,
                    :: std :: cmp :: Eq,
                    :: std :: marker :: Copy,
                    :: std :: clone :: Clone,
                    :: std :: default :: Default,
                    :: std :: fmt :: Debug,
                )]
                #[repr(transparent)]
                pub struct VIRTUAL_ALLOCATION_TYPE(pub u32);
                pub const MEM_COMMIT: VIRTUAL_ALLOCATION_TYPE = VIRTUAL_ALLOCATION_TYPE(4096u32);
                pub const MEM_RESERVE: VIRTUAL_ALLOCATION_TYPE = VIRTUAL_ALLOCATION_TYPE(8192u32);
                pub const MEM_RESET: VIRTUAL_ALLOCATION_TYPE = VIRTUAL_ALLOCATION_TYPE(524288u32);
                pub const MEM_RESET_UNDO: VIRTUAL_ALLOCATION_TYPE =
                    VIRTUAL_ALLOCATION_TYPE(16777216u32);
                pub const MEM_REPLACE_PLACEHOLDER: VIRTUAL_ALLOCATION_TYPE =
                    VIRTUAL_ALLOCATION_TYPE(16384u32);
                pub const MEM_LARGE_PAGES: VIRTUAL_ALLOCATION_TYPE =
                    VIRTUAL_ALLOCATION_TYPE(536870912u32);
                pub const MEM_RESERVE_PLACEHOLDER: VIRTUAL_ALLOCATION_TYPE =
                    VIRTUAL_ALLOCATION_TYPE(262144u32);
                pub const MEM_FREE: VIRTUAL_ALLOCATION_TYPE = VIRTUAL_ALLOCATION_TYPE(65536u32);
                impl ::std::convert::From<u32> for VIRTUAL_ALLOCATION_TYPE {
                    fn from(value: u32) -> Self {
                        Self(value)
                    }
                }
                unsafe impl ::windows::Abi for VIRTUAL_ALLOCATION_TYPE {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                impl ::std::ops::BitOr for VIRTUAL_ALLOCATION_TYPE {
                    type Output = Self;
                    fn bitor(self, rhs: Self) -> Self {
                        Self(self.0 | rhs.0)
                    }
                }
                impl ::std::ops::BitAnd for VIRTUAL_ALLOCATION_TYPE {
                    type Output = Self;
                    fn bitand(self, rhs: Self) -> Self {
                        Self(self.0 & rhs.0)
                    }
                }
                impl ::std::ops::BitOrAssign for VIRTUAL_ALLOCATION_TYPE {
                    fn bitor_assign(&mut self, rhs: Self) {
                        self.0.bitor_assign(rhs.0)
                    }
                }
                impl ::std::ops::BitAndAssign for VIRTUAL_ALLOCATION_TYPE {
                    fn bitand_assign(&mut self, rhs: Self) {
                        self.0.bitand_assign(rhs.0)
                    }
                }
            }
            #[allow(
                unused_variables,
                non_upper_case_globals,
                non_snake_case,
                unused_unsafe,
                non_camel_case_types,
                dead_code,
                clippy::all
            )]
            pub mod SystemServices {
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub union ARM64_NT_NEON128 {
                    pub Anonymous: ARM64_NT_NEON128_0,
                    pub D: [f64; 2],
                    pub S: [f32; 4],
                    pub H: [u16; 8],
                    pub B: [u8; 16],
                }
                impl ARM64_NT_NEON128 {}
                impl ::std::cmp::PartialEq for ARM64_NT_NEON128 {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for ARM64_NT_NEON128 {}
                unsafe impl ::windows::Abi for ARM64_NT_NEON128 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct ARM64_NT_NEON128_0 {
                    pub Low: u64,
                    pub High: i64,
                }
                impl ARM64_NT_NEON128_0 {}
                impl ::std::default::Default for ARM64_NT_NEON128_0 {
                    fn default() -> Self {
                        Self { Low: 0, High: 0 }
                    }
                }
                impl ::std::fmt::Debug for ARM64_NT_NEON128_0 {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("_Anonymous_e__Struct")
                            .field("Low", &self.Low)
                            .field("High", &self.High)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for ARM64_NT_NEON128_0 {
                    fn eq(&self, other: &Self) -> bool {
                        self.Low == other.Low && self.High == other.High
                    }
                }
                impl ::std::cmp::Eq for ARM64_NT_NEON128_0 {}
                unsafe impl ::windows::Abi for ARM64_NT_NEON128_0 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct IMAGE_BASE_RELOCATION {
                    pub VirtualAddress: u32,
                    pub SizeOfBlock: u32,
                }
                impl IMAGE_BASE_RELOCATION {}
                impl ::std::default::Default for IMAGE_BASE_RELOCATION {
                    fn default() -> Self {
                        Self {
                            VirtualAddress: 0,
                            SizeOfBlock: 0,
                        }
                    }
                }
                impl ::std::fmt::Debug for IMAGE_BASE_RELOCATION {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("IMAGE_BASE_RELOCATION")
                            .field("VirtualAddress", &self.VirtualAddress)
                            .field("SizeOfBlock", &self.SizeOfBlock)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for IMAGE_BASE_RELOCATION {
                    fn eq(&self, other: &Self) -> bool {
                        self.VirtualAddress == other.VirtualAddress
                            && self.SizeOfBlock == other.SizeOfBlock
                    }
                }
                impl ::std::cmp::Eq for IMAGE_BASE_RELOCATION {}
                unsafe impl ::windows::Abi for IMAGE_BASE_RELOCATION {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct IMAGE_IMPORT_DESCRIPTOR {
                    pub Anonymous: IMAGE_IMPORT_DESCRIPTOR_0,
                    pub TimeDateStamp: u32,
                    pub ForwarderChain: u32,
                    pub Name: u32,
                    pub FirstThunk: u32,
                }
                impl IMAGE_IMPORT_DESCRIPTOR {}
                impl ::std::cmp::PartialEq for IMAGE_IMPORT_DESCRIPTOR {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IMAGE_IMPORT_DESCRIPTOR {}
                unsafe impl ::windows::Abi for IMAGE_IMPORT_DESCRIPTOR {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub union IMAGE_IMPORT_DESCRIPTOR_0 {
                    pub Characteristics: u32,
                    pub OriginalFirstThunk: u32,
                }
                impl IMAGE_IMPORT_DESCRIPTOR_0 {}
                impl ::std::cmp::PartialEq for IMAGE_IMPORT_DESCRIPTOR_0 {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IMAGE_IMPORT_DESCRIPTOR_0 {}
                unsafe impl ::windows::Abi for IMAGE_IMPORT_DESCRIPTOR_0 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct IMAGE_THUNK_DATA32 {
                    pub u1: IMAGE_THUNK_DATA32_0,
                }
                impl IMAGE_THUNK_DATA32 {}
                impl ::std::cmp::PartialEq for IMAGE_THUNK_DATA32 {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IMAGE_THUNK_DATA32 {}
                unsafe impl ::windows::Abi for IMAGE_THUNK_DATA32 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub union IMAGE_THUNK_DATA32_0 {
                    pub ForwarderString: u32,
                    pub Function: u32,
                    pub Ordinal: u32,
                    pub AddressOfData: u32,
                }
                impl IMAGE_THUNK_DATA32_0 {}
                impl ::std::cmp::PartialEq for IMAGE_THUNK_DATA32_0 {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IMAGE_THUNK_DATA32_0 {}
                unsafe impl ::windows::Abi for IMAGE_THUNK_DATA32_0 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct IMAGE_THUNK_DATA64 {
                    pub u1: IMAGE_THUNK_DATA64_0,
                }
                impl IMAGE_THUNK_DATA64 {}
                impl ::std::cmp::PartialEq for IMAGE_THUNK_DATA64 {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IMAGE_THUNK_DATA64 {}
                unsafe impl ::windows::Abi for IMAGE_THUNK_DATA64 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub union IMAGE_THUNK_DATA64_0 {
                    pub ForwarderString: u64,
                    pub Function: u64,
                    pub Ordinal: u64,
                    pub AddressOfData: u64,
                }
                impl IMAGE_THUNK_DATA64_0 {}
                impl ::std::cmp::PartialEq for IMAGE_THUNK_DATA64_0 {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IMAGE_THUNK_DATA64_0 {}
                unsafe impl ::windows::Abi for IMAGE_THUNK_DATA64_0 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
            }
            #[allow(
                unused_variables,
                non_upper_case_globals,
                non_snake_case,
                unused_unsafe,
                non_camel_case_types,
                dead_code,
                clippy::all
            )]
            pub mod Threading {
                pub unsafe fn GetCurrentProcess() -> super::super::Foundation::HANDLE {
                    #[cfg(windows)]
                    {
                        #[link(name = "KERNEL32")]
                        extern "system" {
                            fn GetCurrentProcess() -> super::super::Foundation::HANDLE;
                        }
                        GetCurrentProcess()
                    }
                    #[cfg(not(windows))]
                    unimplemented!("Unsupported target OS");
                }
                pub unsafe fn GetCurrentThread() -> super::super::Foundation::HANDLE {
                    #[cfg(windows)]
                    {
                        #[link(name = "KERNEL32")]
                        extern "system" {
                            fn GetCurrentThread() -> super::super::Foundation::HANDLE;
                        }
                        GetCurrentThread()
                    }
                    #[cfg(not(windows))]
                    unimplemented!("Unsupported target OS");
                }
                #[derive(:: std :: clone :: Clone)]
                #[repr(C)]
                pub struct PEB {
                    pub Reserved1: [u8; 2],
                    pub BeingDebugged: u8,
                    pub Reserved2: [u8; 1],
                    pub Reserved3: [*mut ::std::ffi::c_void; 2],
                    pub Ldr: *mut PEB_LDR_DATA,
                    pub ProcessParameters: *mut RTL_USER_PROCESS_PARAMETERS,
                    pub Reserved4: [*mut ::std::ffi::c_void; 3],
                    pub AtlThunkSListPtr: *mut ::std::ffi::c_void,
                    pub Reserved5: *mut ::std::ffi::c_void,
                    pub Reserved6: u32,
                    pub Reserved7: *mut ::std::ffi::c_void,
                    pub Reserved8: u32,
                    pub AtlThunkSListPtr32: u32,
                    pub Reserved9: [*mut ::std::ffi::c_void; 45],
                    pub Reserved10: [u8; 96],
                    pub PostProcessInitRoutine: ::std::option::Option<
                        super::WindowsProgramming::PPS_POST_PROCESS_INIT_ROUTINE,
                    >,
                    pub Reserved11: [u8; 128],
                    pub Reserved12: [*mut ::std::ffi::c_void; 1],
                    pub SessionId: u32,
                }
                impl PEB {}
                impl ::std::default::Default for PEB {
                    fn default() -> Self {
                        Self {
                            Reserved1: [0; 2],
                            BeingDebugged: 0,
                            Reserved2: [0; 1],
                            Reserved3: [::std::ptr::null_mut(); 2],
                            Ldr: ::std::ptr::null_mut(),
                            ProcessParameters: ::std::ptr::null_mut(),
                            Reserved4: [::std::ptr::null_mut(); 3],
                            AtlThunkSListPtr: ::std::ptr::null_mut(),
                            Reserved5: ::std::ptr::null_mut(),
                            Reserved6: 0,
                            Reserved7: ::std::ptr::null_mut(),
                            Reserved8: 0,
                            AtlThunkSListPtr32: 0,
                            Reserved9: [::std::ptr::null_mut(); 45],
                            Reserved10: [0; 96],
                            PostProcessInitRoutine: ::std::default::Default::default(),
                            Reserved11: [0; 128],
                            Reserved12: [::std::ptr::null_mut(); 1],
                            SessionId: 0,
                        }
                    }
                }
                impl ::std::fmt::Debug for PEB {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("PEB")
                            .field("Reserved1", &self.Reserved1)
                            .field("BeingDebugged", &self.BeingDebugged)
                            .field("Reserved2", &self.Reserved2)
                            .field("Reserved3", &self.Reserved3)
                            .field("Ldr", &self.Ldr)
                            .field("ProcessParameters", &self.ProcessParameters)
                            .field("Reserved4", &self.Reserved4)
                            .field("AtlThunkSListPtr", &self.AtlThunkSListPtr)
                            .field("Reserved5", &self.Reserved5)
                            .field("Reserved6", &self.Reserved6)
                            .field("Reserved7", &self.Reserved7)
                            .field("Reserved8", &self.Reserved8)
                            .field("AtlThunkSListPtr32", &self.AtlThunkSListPtr32)
                            .field("Reserved9", &self.Reserved9)
                            .field("Reserved10", &self.Reserved10)
                            .field("Reserved11", &self.Reserved11)
                            .field("Reserved12", &self.Reserved12)
                            .field("SessionId", &self.SessionId)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for PEB {
                    fn eq(&self, other: &Self) -> bool {
                        self.Reserved1 == other.Reserved1
                            && self.BeingDebugged == other.BeingDebugged
                            && self.Reserved2 == other.Reserved2
                            && self.Reserved3 == other.Reserved3
                            && self.Ldr == other.Ldr
                            && self.ProcessParameters == other.ProcessParameters
                            && self.Reserved4 == other.Reserved4
                            && self.AtlThunkSListPtr == other.AtlThunkSListPtr
                            && self.Reserved5 == other.Reserved5
                            && self.Reserved6 == other.Reserved6
                            && self.Reserved7 == other.Reserved7
                            && self.Reserved8 == other.Reserved8
                            && self.AtlThunkSListPtr32 == other.AtlThunkSListPtr32
                            && self.Reserved9 == other.Reserved9
                            && self.Reserved10 == other.Reserved10
                            && self.PostProcessInitRoutine.map(|f| f as usize)
                                == other.PostProcessInitRoutine.map(|f| f as usize)
                            && self.Reserved11 == other.Reserved11
                            && self.Reserved12 == other.Reserved12
                            && self.SessionId == other.SessionId
                    }
                }
                impl ::std::cmp::Eq for PEB {}
                #[repr(C)]
                #[doc(hidden)]
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                pub struct PEB_abi {
                    pub Reserved1: [u8; 2],
                    pub BeingDebugged: u8,
                    pub Reserved2: [u8; 1],
                    pub Reserved3: [*mut ::std::ffi::c_void; 2],
                    pub Ldr: *mut PEB_LDR_DATA,
                    pub ProcessParameters: *mut RTL_USER_PROCESS_PARAMETERS,
                    pub Reserved4: [*mut ::std::ffi::c_void; 3],
                    pub AtlThunkSListPtr: *mut ::std::ffi::c_void,
                    pub Reserved5: *mut ::std::ffi::c_void,
                    pub Reserved6: u32,
                    pub Reserved7: *mut ::std::ffi::c_void,
                    pub Reserved8: u32,
                    pub AtlThunkSListPtr32: u32,
                    pub Reserved9: [*mut ::std::ffi::c_void; 45],
                    pub Reserved10: [u8; 96],
                    pub PostProcessInitRoutine: ::windows::RawPtr,
                    pub Reserved11: [u8; 128],
                    pub Reserved12: [*mut ::std::ffi::c_void; 1],
                    pub SessionId: u32,
                }
                unsafe impl ::windows::Abi for PEB {
                    type Abi = PEB_abi;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct PEB_LDR_DATA {
                    pub Reserved1: [u8; 8],
                    pub Reserved2: [*mut ::std::ffi::c_void; 3],
                    pub InMemoryOrderModuleList: super::Kernel::LIST_ENTRY,
                }
                impl PEB_LDR_DATA {}
                impl ::std::default::Default for PEB_LDR_DATA {
                    fn default() -> Self {
                        Self {
                            Reserved1: [0; 8],
                            Reserved2: [::std::ptr::null_mut(); 3],
                            InMemoryOrderModuleList: ::std::default::Default::default(),
                        }
                    }
                }
                impl ::std::fmt::Debug for PEB_LDR_DATA {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("PEB_LDR_DATA")
                            .field("Reserved1", &self.Reserved1)
                            .field("Reserved2", &self.Reserved2)
                            .field("InMemoryOrderModuleList", &self.InMemoryOrderModuleList)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for PEB_LDR_DATA {
                    fn eq(&self, other: &Self) -> bool {
                        self.Reserved1 == other.Reserved1
                            && self.Reserved2 == other.Reserved2
                            && self.InMemoryOrderModuleList == other.InMemoryOrderModuleList
                    }
                }
                impl ::std::cmp::Eq for PEB_LDR_DATA {}
                unsafe impl ::windows::Abi for PEB_LDR_DATA {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct PROCESS_BASIC_INFORMATION {
                    pub Reserved1: *mut ::std::ffi::c_void,
                    pub PebBaseAddress: *mut PEB,
                    pub Reserved2: [*mut ::std::ffi::c_void; 2],
                    pub UniqueProcessId: usize,
                    pub Reserved3: *mut ::std::ffi::c_void,
                }
                impl PROCESS_BASIC_INFORMATION {}
                impl ::std::default::Default for PROCESS_BASIC_INFORMATION {
                    fn default() -> Self {
                        Self {
                            Reserved1: ::std::ptr::null_mut(),
                            PebBaseAddress: ::std::ptr::null_mut(),
                            Reserved2: [::std::ptr::null_mut(); 2],
                            UniqueProcessId: 0,
                            Reserved3: ::std::ptr::null_mut(),
                        }
                    }
                }
                impl ::std::fmt::Debug for PROCESS_BASIC_INFORMATION {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("PROCESS_BASIC_INFORMATION")
                            .field("Reserved1", &self.Reserved1)
                            .field("PebBaseAddress", &self.PebBaseAddress)
                            .field("Reserved2", &self.Reserved2)
                            .field("UniqueProcessId", &self.UniqueProcessId)
                            .field("Reserved3", &self.Reserved3)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for PROCESS_BASIC_INFORMATION {
                    fn eq(&self, other: &Self) -> bool {
                        self.Reserved1 == other.Reserved1
                            && self.PebBaseAddress == other.PebBaseAddress
                            && self.Reserved2 == other.Reserved2
                            && self.UniqueProcessId == other.UniqueProcessId
                            && self.Reserved3 == other.Reserved3
                    }
                }
                impl ::std::cmp::Eq for PROCESS_BASIC_INFORMATION {}
                unsafe impl ::windows::Abi for PROCESS_BASIC_INFORMATION {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct PROCESS_INFORMATION {
                    pub hProcess: super::super::Foundation::HANDLE,
                    pub hThread: super::super::Foundation::HANDLE,
                    pub dwProcessId: u32,
                    pub dwThreadId: u32,
                }
                impl PROCESS_INFORMATION {}
                impl ::std::default::Default for PROCESS_INFORMATION {
                    fn default() -> Self {
                        Self {
                            hProcess: ::std::default::Default::default(),
                            hThread: ::std::default::Default::default(),
                            dwProcessId: 0,
                            dwThreadId: 0,
                        }
                    }
                }
                impl ::std::fmt::Debug for PROCESS_INFORMATION {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("PROCESS_INFORMATION")
                            .field("hProcess", &self.hProcess)
                            .field("hThread", &self.hThread)
                            .field("dwProcessId", &self.dwProcessId)
                            .field("dwThreadId", &self.dwThreadId)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for PROCESS_INFORMATION {
                    fn eq(&self, other: &Self) -> bool {
                        self.hProcess == other.hProcess
                            && self.hThread == other.hThread
                            && self.dwProcessId == other.dwProcessId
                            && self.dwThreadId == other.dwThreadId
                    }
                }
                impl ::std::cmp::Eq for PROCESS_INFORMATION {}
                unsafe impl ::windows::Abi for PROCESS_INFORMATION {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct RTL_USER_PROCESS_PARAMETERS {
                    pub Reserved1: [u8; 16],
                    pub Reserved2: [*mut ::std::ffi::c_void; 10],
                    pub ImagePathName: super::Kernel::UNICODE_STRING,
                    pub CommandLine: super::Kernel::UNICODE_STRING,
                }
                impl RTL_USER_PROCESS_PARAMETERS {}
                impl ::std::default::Default for RTL_USER_PROCESS_PARAMETERS {
                    fn default() -> Self {
                        Self {
                            Reserved1: [0; 16],
                            Reserved2: [::std::ptr::null_mut(); 10],
                            ImagePathName: ::std::default::Default::default(),
                            CommandLine: ::std::default::Default::default(),
                        }
                    }
                }
                impl ::std::fmt::Debug for RTL_USER_PROCESS_PARAMETERS {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("RTL_USER_PROCESS_PARAMETERS")
                            .field("Reserved1", &self.Reserved1)
                            .field("Reserved2", &self.Reserved2)
                            .field("ImagePathName", &self.ImagePathName)
                            .field("CommandLine", &self.CommandLine)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for RTL_USER_PROCESS_PARAMETERS {
                    fn eq(&self, other: &Self) -> bool {
                        self.Reserved1 == other.Reserved1
                            && self.Reserved2 == other.Reserved2
                            && self.ImagePathName == other.ImagePathName
                            && self.CommandLine == other.CommandLine
                    }
                }
                impl ::std::cmp::Eq for RTL_USER_PROCESS_PARAMETERS {}
                unsafe impl ::windows::Abi for RTL_USER_PROCESS_PARAMETERS {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct STARTUPINFOW {
                    pub cb: u32,
                    pub lpReserved: super::super::Foundation::PWSTR,
                    pub lpDesktop: super::super::Foundation::PWSTR,
                    pub lpTitle: super::super::Foundation::PWSTR,
                    pub dwX: u32,
                    pub dwY: u32,
                    pub dwXSize: u32,
                    pub dwYSize: u32,
                    pub dwXCountChars: u32,
                    pub dwYCountChars: u32,
                    pub dwFillAttribute: u32,
                    pub dwFlags: STARTUPINFOW_FLAGS,
                    pub wShowWindow: u16,
                    pub cbReserved2: u16,
                    pub lpReserved2: *mut u8,
                    pub hStdInput: super::super::Foundation::HANDLE,
                    pub hStdOutput: super::super::Foundation::HANDLE,
                    pub hStdError: super::super::Foundation::HANDLE,
                }
                impl STARTUPINFOW {}
                impl ::std::default::Default for STARTUPINFOW {
                    fn default() -> Self {
                        Self {
                            cb: 0,
                            lpReserved: ::std::default::Default::default(),
                            lpDesktop: ::std::default::Default::default(),
                            lpTitle: ::std::default::Default::default(),
                            dwX: 0,
                            dwY: 0,
                            dwXSize: 0,
                            dwYSize: 0,
                            dwXCountChars: 0,
                            dwYCountChars: 0,
                            dwFillAttribute: 0,
                            dwFlags: ::std::default::Default::default(),
                            wShowWindow: 0,
                            cbReserved2: 0,
                            lpReserved2: ::std::ptr::null_mut(),
                            hStdInput: ::std::default::Default::default(),
                            hStdOutput: ::std::default::Default::default(),
                            hStdError: ::std::default::Default::default(),
                        }
                    }
                }
                impl ::std::fmt::Debug for STARTUPINFOW {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("STARTUPINFOW")
                            .field("cb", &self.cb)
                            .field("lpReserved", &self.lpReserved)
                            .field("lpDesktop", &self.lpDesktop)
                            .field("lpTitle", &self.lpTitle)
                            .field("dwX", &self.dwX)
                            .field("dwY", &self.dwY)
                            .field("dwXSize", &self.dwXSize)
                            .field("dwYSize", &self.dwYSize)
                            .field("dwXCountChars", &self.dwXCountChars)
                            .field("dwYCountChars", &self.dwYCountChars)
                            .field("dwFillAttribute", &self.dwFillAttribute)
                            .field("dwFlags", &self.dwFlags)
                            .field("wShowWindow", &self.wShowWindow)
                            .field("cbReserved2", &self.cbReserved2)
                            .field("lpReserved2", &self.lpReserved2)
                            .field("hStdInput", &self.hStdInput)
                            .field("hStdOutput", &self.hStdOutput)
                            .field("hStdError", &self.hStdError)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for STARTUPINFOW {
                    fn eq(&self, other: &Self) -> bool {
                        self.cb == other.cb
                            && self.lpReserved == other.lpReserved
                            && self.lpDesktop == other.lpDesktop
                            && self.lpTitle == other.lpTitle
                            && self.dwX == other.dwX
                            && self.dwY == other.dwY
                            && self.dwXSize == other.dwXSize
                            && self.dwYSize == other.dwYSize
                            && self.dwXCountChars == other.dwXCountChars
                            && self.dwYCountChars == other.dwYCountChars
                            && self.dwFillAttribute == other.dwFillAttribute
                            && self.dwFlags == other.dwFlags
                            && self.wShowWindow == other.wShowWindow
                            && self.cbReserved2 == other.cbReserved2
                            && self.lpReserved2 == other.lpReserved2
                            && self.hStdInput == other.hStdInput
                            && self.hStdOutput == other.hStdOutput
                            && self.hStdError == other.hStdError
                    }
                }
                impl ::std::cmp::Eq for STARTUPINFOW {}
                unsafe impl ::windows::Abi for STARTUPINFOW {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(
                    :: std :: cmp :: PartialEq,
                    :: std :: cmp :: Eq,
                    :: std :: marker :: Copy,
                    :: std :: clone :: Clone,
                    :: std :: default :: Default,
                    :: std :: fmt :: Debug,
                )]
                #[repr(transparent)]
                pub struct STARTUPINFOW_FLAGS(pub u32);
                pub const STARTF_FORCEONFEEDBACK: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(64u32);
                pub const STARTF_FORCEOFFFEEDBACK: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(128u32);
                pub const STARTF_PREVENTPINNING: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(8192u32);
                pub const STARTF_RUNFULLSCREEN: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(32u32);
                pub const STARTF_TITLEISAPPID: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(4096u32);
                pub const STARTF_TITLEISLINKNAME: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(2048u32);
                pub const STARTF_UNTRUSTEDSOURCE: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(32768u32);
                pub const STARTF_USECOUNTCHARS: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(8u32);
                pub const STARTF_USEFILLATTRIBUTE: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(16u32);
                pub const STARTF_USEHOTKEY: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(512u32);
                pub const STARTF_USEPOSITION: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(4u32);
                pub const STARTF_USESHOWWINDOW: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(1u32);
                pub const STARTF_USESIZE: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(2u32);
                pub const STARTF_USESTDHANDLES: STARTUPINFOW_FLAGS = STARTUPINFOW_FLAGS(256u32);
                impl ::std::convert::From<u32> for STARTUPINFOW_FLAGS {
                    fn from(value: u32) -> Self {
                        Self(value)
                    }
                }
                unsafe impl ::windows::Abi for STARTUPINFOW_FLAGS {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                impl ::std::ops::BitOr for STARTUPINFOW_FLAGS {
                    type Output = Self;
                    fn bitor(self, rhs: Self) -> Self {
                        Self(self.0 | rhs.0)
                    }
                }
                impl ::std::ops::BitAnd for STARTUPINFOW_FLAGS {
                    type Output = Self;
                    fn bitand(self, rhs: Self) -> Self {
                        Self(self.0 & rhs.0)
                    }
                }
                impl ::std::ops::BitOrAssign for STARTUPINFOW_FLAGS {
                    fn bitor_assign(&mut self, rhs: Self) {
                        self.0.bitor_assign(rhs.0)
                    }
                }
                impl ::std::ops::BitAndAssign for STARTUPINFOW_FLAGS {
                    fn bitand_assign(&mut self, rhs: Self) {
                        self.0.bitand_assign(rhs.0)
                    }
                }
            }
            #[allow(
                unused_variables,
                non_upper_case_globals,
                non_snake_case,
                unused_unsafe,
                non_camel_case_types,
                dead_code,
                clippy::all
            )]
            pub mod WindowsProgramming {
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct CLIENT_ID {
                    pub UniqueProcess: super::super::Foundation::HANDLE,
                    pub UniqueThread: super::super::Foundation::HANDLE,
                }
                impl CLIENT_ID {}
                impl ::std::default::Default for CLIENT_ID {
                    fn default() -> Self {
                        Self {
                            UniqueProcess: ::std::default::Default::default(),
                            UniqueThread: ::std::default::Default::default(),
                        }
                    }
                }
                impl ::std::fmt::Debug for CLIENT_ID {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("CLIENT_ID")
                            .field("UniqueProcess", &self.UniqueProcess)
                            .field("UniqueThread", &self.UniqueThread)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for CLIENT_ID {
                    fn eq(&self, other: &Self) -> bool {
                        self.UniqueProcess == other.UniqueProcess
                            && self.UniqueThread == other.UniqueThread
                    }
                }
                impl ::std::cmp::Eq for CLIENT_ID {}
                unsafe impl ::windows::Abi for CLIENT_ID {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct IO_STATUS_BLOCK {
                    pub Anonymous: IO_STATUS_BLOCK_0,
                    pub Information: usize,
                }
                impl IO_STATUS_BLOCK {}
                impl ::std::cmp::PartialEq for IO_STATUS_BLOCK {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IO_STATUS_BLOCK {}
                unsafe impl ::windows::Abi for IO_STATUS_BLOCK {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub union IO_STATUS_BLOCK_0 {
                    pub Status: super::super::Foundation::NTSTATUS,
                    pub Pointer: *mut ::std::ffi::c_void,
                }
                impl IO_STATUS_BLOCK_0 {}
                impl ::std::cmp::PartialEq for IO_STATUS_BLOCK_0 {
                    fn eq(&self, _other: &Self) -> bool {
                        unimplemented!()
                    }
                }
                impl ::std::cmp::Eq for IO_STATUS_BLOCK_0 {}
                unsafe impl ::windows::Abi for IO_STATUS_BLOCK_0 {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct OBJECT_ATTRIBUTES {
                    pub Length: u32,
                    pub RootDirectory: super::super::Foundation::HANDLE,
                    pub ObjectName: *mut super::Kernel::UNICODE_STRING,
                    pub Attributes: u32,
                    pub SecurityDescriptor: *mut ::std::ffi::c_void,
                    pub SecurityQualityOfService: *mut ::std::ffi::c_void,
                }
                impl OBJECT_ATTRIBUTES {}
                impl ::std::default::Default for OBJECT_ATTRIBUTES {
                    fn default() -> Self {
                        Self {
                            Length: 0,
                            RootDirectory: ::std::default::Default::default(),
                            ObjectName: ::std::ptr::null_mut(),
                            Attributes: 0,
                            SecurityDescriptor: ::std::ptr::null_mut(),
                            SecurityQualityOfService: ::std::ptr::null_mut(),
                        }
                    }
                }
                impl ::std::fmt::Debug for OBJECT_ATTRIBUTES {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("OBJECT_ATTRIBUTES")
                            .field("Length", &self.Length)
                            .field("RootDirectory", &self.RootDirectory)
                            .field("ObjectName", &self.ObjectName)
                            .field("Attributes", &self.Attributes)
                            .field("SecurityDescriptor", &self.SecurityDescriptor)
                            .field("SecurityQualityOfService", &self.SecurityQualityOfService)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for OBJECT_ATTRIBUTES {
                    fn eq(&self, other: &Self) -> bool {
                        self.Length == other.Length
                            && self.RootDirectory == other.RootDirectory
                            && self.ObjectName == other.ObjectName
                            && self.Attributes == other.Attributes
                            && self.SecurityDescriptor == other.SecurityDescriptor
                            && self.SecurityQualityOfService == other.SecurityQualityOfService
                    }
                }
                impl ::std::cmp::Eq for OBJECT_ATTRIBUTES {}
                unsafe impl ::windows::Abi for OBJECT_ATTRIBUTES {
                    type Abi = Self;
                    type DefaultType = Self;
                }
                pub type PPS_POST_PROCESS_INIT_ROUTINE = unsafe extern "system" fn();
                #[derive(:: std :: clone :: Clone, :: std :: marker :: Copy)]
                #[repr(C)]
                pub struct PUBLIC_OBJECT_TYPE_INFORMATION {
                    pub TypeName: super::Kernel::UNICODE_STRING,
                    pub Reserved: [u32; 22],
                }
                impl PUBLIC_OBJECT_TYPE_INFORMATION {}
                impl ::std::default::Default for PUBLIC_OBJECT_TYPE_INFORMATION {
                    fn default() -> Self {
                        Self {
                            TypeName: ::std::default::Default::default(),
                            Reserved: [0; 22],
                        }
                    }
                }
                impl ::std::fmt::Debug for PUBLIC_OBJECT_TYPE_INFORMATION {
                    fn fmt(&self, fmt: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                        fmt.debug_struct("PUBLIC_OBJECT_TYPE_INFORMATION")
                            .field("TypeName", &self.TypeName)
                            .field("Reserved", &self.Reserved)
                            .finish()
                    }
                }
                impl ::std::cmp::PartialEq for PUBLIC_OBJECT_TYPE_INFORMATION {
                    fn eq(&self, other: &Self) -> bool {
                        self.TypeName == other.TypeName && self.Reserved == other.Reserved
                    }
                }
                impl ::std::cmp::Eq for PUBLIC_OBJECT_TYPE_INFORMATION {}
                unsafe impl ::windows::Abi for PUBLIC_OBJECT_TYPE_INFORMATION {
                    type Abi = Self;
                    type DefaultType = Self;
                }
            }
        }
    }
}
