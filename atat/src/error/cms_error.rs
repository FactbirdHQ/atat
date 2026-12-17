/// Enumeration of message errors, as defined in 3GPP TS 27.005 version 10
/// section 3.2.5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct RawCmsError(u16);

/// Known CMS error codes.
#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CmsError {
    /// nick=MeFailure
    MeFailure = 300,
    /// nick=SmsServiceReserved
    SmsServiceReserved = 301,
    /// nick=NotAllowed
    NotAllowed = 302,
    /// nick=NotSupported
    NotSupported = 303,
    /// nick=InvalidPduParameter
    InvalidPduParameter = 304,
    /// nick=InvalidTextParameter
    InvalidTextParameter = 305,
    /// nick=SimNotInserted
    SimNotInserted = 310,
    /// nick=SimPin
    SimPin = 311,
    /// nick=PhSimPin
    PhSimPin = 312,
    /// nick=SimFailure
    SimFailure = 313,
    /// nick=SimBusy
    SimBusy = 314,
    /// nick=SimWrong
    SimWrong = 315,
    /// nick=SimPuk
    SimPuk = 316,
    /// nick=SimPin2
    SimPin2 = 317,
    /// nick=SimPuk2
    SimPuk2 = 318,
    /// nick=MemoryFailure
    MemoryFailure = 320,
    /// nick=InvalidIndex
    InvalidIndex = 321,
    /// nick=MemoryFull
    MemoryFull = 322,
    /// nick=SmscAddressUnknown
    SmscAddressUnknown = 330,
    /// nick=NoNetwork
    NoNetwork = 331,
    /// nick=NetworkTimeout
    NetworkTimeout = 332,
    /// nick=NoCnmaAckExpected
    NoCnmaAckExpected = 340,
    /// nick=Unknown
    Unknown = 500,
}

impl RawCmsError {
    /// Returns the raw error code.
    #[must_use]
    pub const fn code(self) -> u16 {
        self.0
    }

    /// Builds an error from a known error code.
    #[must_use]
    pub const fn from_known(error: CmsError) -> Self {
        Self(error as u16)
    }

    /// Returns the known error code, if it is known.
    #[must_use]
    pub const fn to_known(self) -> Option<CmsError> {
        use CmsError::*;
        Some(match self.0 {
            300 => MeFailure,
            301 => SmsServiceReserved,
            302 => NotAllowed,
            303 => NotSupported,
            304 => InvalidPduParameter,
            305 => InvalidTextParameter,
            310 => SimNotInserted,
            311 => SimPin,
            312 => PhSimPin,
            313 => SimFailure,
            314 => SimBusy,
            315 => SimWrong,
            316 => SimPuk,
            317 => SimPin2,
            318 => SimPuk2,
            320 => MemoryFailure,
            321 => InvalidIndex,
            322 => MemoryFull,
            330 => SmscAddressUnknown,
            331 => NoNetwork,
            332 => NetworkTimeout,
            340 => NoCnmaAckExpected,
            500 => Unknown,
            _ => return None,
        })
    }

    /// Returns true if the error code is a relay protocol error
    /// (3GPP TS 24.011 \[6\] clause E.2, between 0 and 127)
    #[must_use]
    pub const fn is_relay_protocol_error(self) -> bool {
        self.0 <= 127
    }

    /// Returns true if the error code is a transfer protocol error
    /// (3GPP TS 23.040 \[3\] clause 9.2.3.22, between 128 and 255)
    #[must_use]
    pub const fn is_transfer_protocol_error(self) -> bool {
        self.0 >= 128 && self.0 <= 255
    }

    /// Returns true if the error code is reserved (between 256 and 511).
    pub const fn is_reserved(self) -> bool {
        self.0 >= 256 && self.0 <= 511
    }

    /// Returns true if the error code is manufacturer specific (512 and above).
    pub const fn is_manufacturer_specific(self) -> bool {
        self.0 >= 512
    }
}

impl CmsError {
    pub const fn to_str(self) -> &'static str {
        use CmsError::*;
        match self {
            MeFailure => "ME failure",
            SmsServiceReserved => "SMS service reserved",
            NotAllowed => "Operation not allowed",
            NotSupported => "Operation not supported",
            InvalidPduParameter => "Invalid PDU mode parameter",
            InvalidTextParameter => "Invalid text mode parameter",
            SimNotInserted => "SIM not inserted",
            SimPin => "SIM PIN required",
            PhSimPin => "PH-SIM PIN required",
            SimFailure => "SIM failure",
            SimBusy => "SIM busy",
            SimWrong => "SIM wrong",
            SimPuk => "SIM PUK required",
            SimPin2 => "SIM PIN2 required",
            SimPuk2 => "SIM PUK2 required",
            MemoryFailure => "Memory failure",
            InvalidIndex => "Invalid index",
            MemoryFull => "Memory full",
            SmscAddressUnknown => "SMSC address unknown",
            NoNetwork => "No network",
            NetworkTimeout => "Network timeout",
            NoCnmaAckExpected => "No CNMA acknowledgement expected",
            Unknown => "Unknown error code",
        }
    }
}

impl From<u16> for RawCmsError {
    fn from(v: u16) -> Self {
        Self(v)
    }
}

impl From<RawCmsError> for u16 {
    fn from(error: RawCmsError) -> Self {
        error.0
    }
}

impl PartialEq<u16> for RawCmsError {
    fn eq(&self, other: &u16) -> bool {
        self.0 == *other
    }
}

impl PartialEq<RawCmsError> for u16 {
    fn eq(&self, other: &RawCmsError) -> bool {
        *self == other.0
    }
}

impl From<CmsError> for RawCmsError {
    fn from(error: CmsError) -> Self {
        Self::from_known(error)
    }
}

impl From<CmsError> for u16 {
    fn from(error: CmsError) -> Self {
        error as u16
    }
}

impl TryFrom<RawCmsError> for CmsError {
    type Error = RawCmsError;

    fn try_from(error: RawCmsError) -> Result<Self, Self::Error> {
        error.to_known().ok_or(error)
    }
}

impl TryFrom<u16> for CmsError {
    type Error = RawCmsError;

    fn try_from(error: u16) -> Result<Self, Self::Error> {
        RawCmsError(error).try_into()
    }
}

#[cfg(feature = "string_errors")]
impl CmsError {
    pub const fn from_msg(s: &[u8]) -> Self {
        use CmsError::*;
        // FIXME:
        match s {
            b"ME failure" => MeFailure,
            b"SMS service reserved" => SmsServiceReserved,
            b"Operation not allowed" => NotAllowed,
            b"Operation not supported" => NotSupported,
            b"Invalid PDU mode parameter" => InvalidPduParameter,
            b"Invalid text mode parameter" => InvalidTextParameter,
            b"SIM not inserted" => SimNotInserted,
            b"SIM PIN required" => SimPin,
            b"SIM failure" => SimFailure,
            b"SIM busy" => SimBusy,
            b"SIM wrong" => SimWrong,
            b"SIM PUK required" => SimPuk,
            b"Memory failure" => MemoryFailure,
            b"Invalid index" => InvalidIndex,
            b"Memory full" => MemoryFull,
            b"SMSC address unknown" => SmscAddressUnknown,
            b"No network" => NoNetwork,
            b"Network timeout" => NetworkTimeout,
            _ => Unknown,
        }
    }
}

#[cfg(feature = "string_errors")]
impl RawCmsError {
    pub const fn from_msg(s: &[u8]) -> Self {
        Self(CmsError::from_msg(s) as u16)
    }
}

impl core::fmt::Display for CmsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.to_str())
    }
}

impl core::fmt::Display for RawCmsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(error) = self.to_known() {
            write!(f, "{}", error)
        } else if self.is_relay_protocol_error() {
            write!(f, "Relay protocol error {}", self.0)
        } else if self.is_transfer_protocol_error() {
            write!(f, "Transfer protocol error {}", self.0)
        } else if self.is_reserved() {
            write!(f, "Unknown reserved error {}", self.0)
        } else {
            write!(f, "Manufacturer specific error {}", self.0)
        }
    }
}

#[cfg(feature = "defmt")]
impl<'a> defmt::Format for RawCmsError {
    fn format(&self, f: defmt::Formatter) {
        if let Some(error) = self.to_known() {
            defmt::write!(f, "{}", error)
        } else if self.is_relay_protocol_error() {
            defmt::write!(f, "Relay protocol error {}", self.0)
        } else if self.is_transfer_protocol_error() {
            defmt::write!(f, "Transfer protocol error {}", self.0)
        } else if self.is_reserved() {
            defmt::write!(f, "Unknown reserved error {}", self.0)
        } else {
            defmt::write!(f, "Manufacturer specific error {}", self.0)
        }
    }
}
