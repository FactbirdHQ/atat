/// Enumeration of Mobile Equipment errors, as defined in 3GPP TS 27.007
/// v17.1.0, section 9.2 (Mobile termination error result code +CME ERROR).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct RawCmeError(u16);

/// Known CME error codes.
#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum CmeError {
    /// nick=PhoneFailure
    PhoneFailure = 0,
    /// nick=NoConnection
    NoConnection = 1,
    /// nick=LinkReserved
    LinkReserved = 2,
    /// nick=NotAllowed
    NotAllowed = 3,
    /// nick=NotSupported
    NotSupported = 4,
    /// nick=PhSimPin
    PhSimPin = 5,
    /// nick=PhFsimPin
    PhFsimPin = 6,
    /// nick=PhFsimPuk
    PhFsimPuk = 7,
    /// nick=SimNotInserted
    SimNotInserted = 10,
    /// nick=SimPin
    SimPin = 11,
    /// nick=SimPuk
    SimPuk = 12,
    /// nick=SimFailure
    SimFailure = 13,
    /// nick=SimBusy
    SimBusy = 14,
    /// nick=SimWrong
    SimWrong = 15,
    /// nick=IncorrectPassword
    IncorrectPassword = 16,
    /// nick=SimPin2
    SimPin2 = 17,
    /// nick=SimPuk2
    SimPuk2 = 18,
    /// nick=MemoryFull
    MemoryFull = 20,
    /// nick=InvalidIndex
    InvalidIndex = 21,
    /// nick=NotFound
    NotFound = 22,
    /// nick=MemoryFailure
    MemoryFailure = 23,
    /// nick=TextTooLong
    TextTooLong = 24,
    /// nick=InvalidChars
    InvalidChars = 25,
    /// nick=DialStringTooLong
    DialStringTooLong = 26,
    /// nick=DialStringInvalid
    DialStringInvalid = 27,
    /// nick=NoNetwork
    NoNetwork = 30,
    /// nick=NetworkTimeout
    NetworkTimeout = 31,
    /// nick=NetworkNotAllowed
    NetworkNotAllowed = 32,
    /// nick=NetworkPin
    NetworkPin = 40,
    /// nick=NetworkPuk
    NetworkPuk = 41,
    /// nick=NetworkSubsetPin
    NetworkSubsetPin = 42,
    /// nick=NetworkSubsetPuk
    NetworkSubsetPuk = 43,
    /// nick=ServicePin
    ServicePin = 44,
    /// nick=ServicePuk
    ServicePuk = 45,
    /// nick=CorpPin
    CorpPin = 46,
    /// nick=CorpPuk
    CorpPuk = 47,
    /// nick=HiddenKeyRequired
    HiddenKeyRequired = 48,
    /// nick=EapMethodNotSupported
    EapMethodNotSupported = 49,
    /// nick=IncorrectParameters
    IncorrectParameters = 50,
    /// nick=CommandDisabled
    CommandDisabled = 51,
    /// nick=CommandAborted
    CommandAborted = 52,
    /// nick=NotAttachedRestricted
    NotAttachedRestricted = 53,
    /// nick=NotAllowedEmergencyOnly
    NotAllowedEmergencyOnly = 54,
    /// nick=NotAllowedRestricted
    NotAllowedRestricted = 55,
    /// nick=FixedDialNumberOnly
    FixedDialNumberOnly = 56,
    /// nick=TemporarilyOutOfService
    TemporarilyOutOfService = 57,
    /// nick=LanguageOrAlphabetNotSupported
    LanguageOrAlphabetNotSupported = 58,
    /// nick=UnexpectedDataValue
    UnexpectedDataValue = 59,
    /// nick=SystemFailure
    SystemFailure = 60,
    /// nick=DataMissing
    DataMissing = 61,
    /// nick=CallBarred
    CallBarred = 62,
    /// nick=MessageWaitingIndicationSubscriptionFailure
    MessageWaitingIndicationSubscriptionFailure = 63,
    /// nick=Unknown
    Unknown = 100,
    /// nick=ImsiUnknownInHss
    ImsiUnknownInHss = 102,
    /// nick=IllegalUe
    IllegalUe = 103,
    /// nick=ImsiUnknownInVlr
    ImsiUnknownInVlr = 104,
    /// nick=ImeiNotAccepted
    ImeiNotAccepted = 105,
    /// nick=IllegalMe
    IllegalMe = 106,
    /// nick=PsServicesNotAllowed
    PsServicesNotAllowed = 107,
    /// nick=PsAndNonPsServicesNotAllowed
    PsAndNonPsServicesNotAllowed = 108,
    /// nick=UeIdentityNotDerivedFromNetwork
    UeIdentityNotDerivedFromNetwork = 109,
    /// nick=ImplicitlyDetached
    ImplicitlyDetached = 110,
    /// nick=PlmnNotAllowed
    PlmnNotAllowed = 111,
    /// nick=AreaNotAllowed
    AreaNotAllowed = 112,
    /// nick=RoamingNotAllowedInArea
    RoamingNotAllowedInArea = 113,
    /// nick=PsServicesNotAllowedInPlmn
    PsServicesNotAllowedInPlmn = 114,
    /// nick=NoCellsInArea
    NoCellsInArea = 115,
    /// nick=MscTemporarilyNotReachable
    MscTemporarilyNotReachable = 116,
    /// nick=NetworkFailureAttach
    NetworkFailureAttach = 117,
    /// nick=CsDomainUnavailable
    CsDomainUnavailable = 118,
    /// nick=EsmFailure
    EsmFailure = 119,
    /// nick=Congestion
    Congestion = 122,
    /// nick=MbmsBearerCapabilitiesInsufficientForService
    MbmsBearerCapabilitiesInsufficientForService = 124,
    /// nick=NotAuthorizedForCsg
    NotAuthorizedForCsg = 125,
    /// nick=InsufficientResources
    InsufficientResources = 126,
    /// nick=MissingOrUnknownApn
    MissingOrUnknownApn = 127,
    /// nick=UnknownPdpAddressOrType
    UnknownPdpAddressOrType = 128,
    /// nick=UserAuthenticationFailed
    UserAuthenticationFailed = 129,
    /// nick=ActivationRejectedByGgsnOrGw
    ActivationRejectedByGgsnOrGw = 130,
    /// nick=ActivationRejectedUnspecified
    ActivationRejectedUnspecified = 131,
    /// nick=ServiceOptionNotSupported
    ServiceOptionNotSupported = 132,
    /// nick=ServiceOptionNotSubscribed
    ServiceOptionNotSubscribed = 133,
    /// nick=ServiceOptionOutOfOrder
    ServiceOptionOutOfOrder = 134,
    /// nick=NsapiOrPtiAlreadyInUse
    NsapiOrPtiAlreadyInUse = 135,
    /// nick=RegularDeactivation
    RegularDeactivation = 136,
    /// nick=QosNotAccepted
    QosNotAccepted = 137,
    /// nick=CallCannotBeIdentified
    CallCannotBeIdentified = 138,
    /// nick=CsServiceTemporarilyUnavailable
    CsServiceTemporarilyUnavailable = 139,
    /// nick=FeatureNotSupported
    FeatureNotSupported = 140,
    /// nick=SemanticErrorInTftOperation
    SemanticErrorInTftOperation = 141,
    /// nick=SyntacticalErrorInTftOperation
    SyntacticalErrorInTftOperation = 142,
    /// nick=UnknownPdpContext
    UnknownPdpContext = 143,
    /// nick=SemanticErrorsInPacketFilter
    SemanticErrorsInPacketFilter = 144,
    /// nick=SyntacticalErrorsInPacketFilter
    SyntacticalErrorInPacketFilter = 145,
    /// nick=PdpContextWithoutTftAlreadyActivated
    PdpContextWithoutTftAlreadyActivated = 146,
    /// nick=MulticastGroupMembershipTimeout
    MulticastGroupMembershipTimeout = 147,
    /// nick=GprsUnknown
    GprsUnknown = 148,
    /// nick=PdpAuthFailure
    PdpAuthFailure = 149,
    /// nick=InvalidMobileClass
    InvalidMobileClass = 150,
    /// nick=LastPdnDisconnectionNotAllowedLegacy
    LastPdnDisconnectionNotAllowedLegacy = 151,
    /// nick=LastPdnDisconnectionNotAllowed
    LastPdnDisconnectionNotAllowed = 171,
    /// nick=SemanticallyIncorrectMessage
    SemanticallyIncorrectMessage = 172,
    /// nick=InvalidMandatoryInformation
    InvalidMandatoryInformation = 173,
    /// nick=MessageTypeNotImplemented
    MessageTypeNotImplemented = 174,
    /// nick=ConditionalIeError
    ConditionalIeError = 175,
    /// nick=UnspecifiedProtocolError
    UnspecifiedProtocolError = 176,
    /// nick=OperatorDeterminedBarring
    OperatorDeterminedBarring = 177,
    /// nick=MaximumNumberOfBearersReached
    MaximumNumberOfBearersReached = 178,
    /// nick=RequestedApnNotSupported
    RequestedApnNotSupported = 179,
    /// nick=RequestRejectedBcmViolation
    RequestRejectedBcmViolation = 180,
    /// nick=UnsupportedQciOr5qiValue
    UnsupportedQciOr5QiValue = 181,
    /// nick=UserDataViaControlPlaneCongested
    UserDataViaControlPlaneCongested = 182,
    /// nick=SmsProvidedViaGprsInRoutingArea
    SmsProvidedViaGprsInRoutingArea = 183,
    /// nick=InvalidPtiValue
    InvalidPtiValue = 184,
    /// nick=NoBearerActivated
    NoBearerActivated = 185,
    /// nick=MessageNotCompatibleWithProtocolState
    MessageNotCompatibleWithProtocolState = 186,
    /// nick=RecoveryOnTimerExpiry
    RecoveryOnTimerExpiry = 187,
    /// nick=InvalidTransactionIdValue
    InvalidTransactionIdValue = 188,
    /// nick=ServiceOptionNotAuthorizedInPlmn
    ServiceOptionNotAuthorizedInPlmn = 189,
    /// nick=NetworkFailureActivation
    NetworkFailureActivation = 190,
    /// nick=ReactivationRequested
    ReactivationRequested = 191,
    /// nick=Ipv4OnlyAllowed
    Ipv4OnlyAllowed = 192,
    /// nick=Ipv6OnlyAllowed
    Ipv6OnlyAllowed = 193,
    /// nick=SingleAddressBearersOnlyAllowed
    SingleAddressBearersOnlyAllowed = 194,
    /// nick=CollisionWithNetworkInitiatedRequest
    CollisionWithNetworkInitiatedRequest = 195,
    /// nick=Ipv4v6OnlyAllowed
    Ipv4V6OnlyAllowed = 196,
    /// nick=NonIpOnlyAllowed
    NonIpOnlyAllowed = 197,
    /// nick=BearerHandlingUnsupported
    BearerHandlingUnsupported = 198,
    /// nick=ApnRestrictionIncompatible
    ApnRestrictionIncompatible = 199,
    /// nick=MultipleAccessToPdnConnectionNotAllowed
    MultipleAccessToPdnConnectionNotAllowed = 200,
    /// nick=EsmInformationNotReceived
    EsmInformationNotReceived = 201,
    /// nick=PdnConnectionNonexistent
    PdnConnectionNonexistent = 202,
    /// nick=MultiplePdnConnectionSameApnNotAllowed
    MultiplePdnConnectionSameApnNotAllowed = 203,
    /// nick=SevereNetworkFailure
    SevereNetworkFailure = 204,
    /// nick=InsufficientResourcesForSliceAndDnn
    InsufficientResourcesForSliceAndDnn = 205,
    /// nick=UnsupportedSscMode
    UnsupportedSscMode = 206,
    /// nick=InsufficientResourcesForSlice
    InsufficientResourcesForSlice = 207,
    /// nick=MessageTypeNotCompatibleWithProtocolState
    MessageTypeNotCompatibleWithProtocolState = 208,
    /// nick=IeNotImplemented
    IeNotImplemented = 209,
    /// nick=N1ModeNotAllowed
    N1ModeNotAllowed = 210,
    /// nick=RestrictedServiceArea
    RestrictedServiceArea = 211,
    /// nick=LadnUnavailable
    LadnUnavailable = 212,
    /// nick=MissingOrUnknownDnnInSlice
    MissingOrUnknownDnnInSlice = 213,
    /// nick=NkgsiAlreadyInUse
    NgksiAlreadyInUse = 214,
    /// nick=PayloadNotForwarded
    PayloadNotForwarded = 215,
    /// nick=Non3gppAccessTo5gcnNotAllowed
    Non3GppAccessTo5GcnNotAllowed = 216,
    /// nick=ServingNetworkNotAuthorized
    ServingNetworkNotAuthorized = 217,
    /// nick=DnnNotSupportedInSlice
    DnnNotSupportedInSlice = 218,
    /// nick=InsufficientUserPlaneResourcesForPduSession
    InsufficientUserPlaneResourcesForPduSessio = 219,
    /// nick=OutOfLadnServiceArea
    OutOfLadnServiceArea = 220,
    /// nick=PtiMismatch
    PtiMismatch = 221,
    /// nick=MaxDataRateForUserPlaneIntegrityTooLow
    MaxDataRateForUserPlaneIntegrityTooLow = 222,
    /// nick=SemanticErrorInQosOperation
    SemanticErrorInQosOperation = 223,
    /// nick=SyntacticalErrorInQosOperation
    SyntacticalErrorInQosOperation = 224,
    /// nick=InvalidMappedEpsBearerIdentity
    InvalidMappedEpsBearerIdentity = 225,
    /// nick=RedirectionTo5gcnRequired
    RedirectionTo5GcnRequired = 226,
    /// nick=RedirectionToEpcRequired
    RedirectionToEpcRequired = 227,
    /// nick=TemporarilyUnauthorizedForSnpn
    TemporarilyUnauthorizedForSnpn = 228,
    /// nick=PermanentlyUnauthorizedForSnpn
    PermanentlyUnauthorizedForSnpn = 229,
    /// nick=EthernetOnlyAllowed
    EthernetOnlyAllowed = 230,
    /// nick=UnauthorizedForCag
    UnauthorizedForCag = 231,
    /// nick=NoNetworkSlicesAvailable
    NoNetworkSlicesAvailable = 232,
    /// nick=WirelineAccessAreaNotAllowed
    WirelineAccessAreaNotAllowed = 233,
}

impl RawCmeError {
    /// Returns the raw error code.
    #[must_use]
    pub const fn code(self) -> u16 {
        self.0
    }

    /// Builds an error from a known error code.
    #[must_use]
    pub const fn from_known(error: CmeError) -> Self {
        Self(error as u16)
    }

    /// Returns the known error code, if it is known.
    #[must_use]
    pub const fn to_known(self) -> Option<CmeError> {
        use CmeError::*;
        Some(match self.0 {
            0 => PhoneFailure,
            1 => NoConnection,
            2 => LinkReserved,
            3 => NotAllowed,
            4 => NotSupported,
            5 => PhSimPin,
            6 => PhFsimPin,
            7 => PhFsimPuk,
            10 => SimNotInserted,
            11 => SimPin,
            12 => SimPuk,
            13 => SimFailure,
            14 => SimBusy,
            15 => SimWrong,
            16 => IncorrectPassword,
            17 => SimPin2,
            18 => SimPuk2,
            20 => MemoryFull,
            21 => InvalidIndex,
            22 => NotFound,
            23 => MemoryFailure,
            24 => TextTooLong,
            25 => InvalidChars,
            26 => DialStringTooLong,
            27 => DialStringInvalid,
            30 => NoNetwork,
            31 => NetworkTimeout,
            32 => NetworkNotAllowed,
            40 => NetworkPin,
            41 => NetworkPuk,
            42 => NetworkSubsetPin,
            43 => NetworkSubsetPuk,
            44 => ServicePin,
            45 => ServicePuk,
            46 => CorpPin,
            47 => CorpPuk,
            48 => HiddenKeyRequired,
            49 => EapMethodNotSupported,
            50 => IncorrectParameters,
            51 => CommandDisabled,
            52 => CommandAborted,
            53 => NotAttachedRestricted,
            54 => NotAllowedEmergencyOnly,
            55 => NotAllowedRestricted,
            56 => FixedDialNumberOnly,
            57 => TemporarilyOutOfService,
            58 => LanguageOrAlphabetNotSupported,
            59 => UnexpectedDataValue,
            60 => SystemFailure,
            61 => DataMissing,
            62 => CallBarred,
            63 => MessageWaitingIndicationSubscriptionFailure,
            100 => Unknown,
            102 => ImsiUnknownInHss,
            103 => IllegalUe,
            104 => ImsiUnknownInVlr,
            105 => ImeiNotAccepted,
            106 => IllegalMe,
            107 => PsServicesNotAllowed,
            108 => PsAndNonPsServicesNotAllowed,
            109 => UeIdentityNotDerivedFromNetwork,
            110 => ImplicitlyDetached,
            111 => PlmnNotAllowed,
            112 => AreaNotAllowed,
            113 => RoamingNotAllowedInArea,
            114 => PsServicesNotAllowedInPlmn,
            115 => NoCellsInArea,
            116 => MscTemporarilyNotReachable,
            117 => NetworkFailureAttach,
            118 => CsDomainUnavailable,
            119 => EsmFailure,
            122 => Congestion,
            124 => MbmsBearerCapabilitiesInsufficientForService,
            125 => NotAuthorizedForCsg,
            126 => InsufficientResources,
            127 => MissingOrUnknownApn,
            128 => UnknownPdpAddressOrType,
            129 => UserAuthenticationFailed,
            130 => ActivationRejectedByGgsnOrGw,
            131 => ActivationRejectedUnspecified,
            132 => ServiceOptionNotSupported,
            133 => ServiceOptionNotSubscribed,
            134 => ServiceOptionOutOfOrder,
            135 => NsapiOrPtiAlreadyInUse,
            136 => RegularDeactivation,
            137 => QosNotAccepted,
            138 => CallCannotBeIdentified,
            139 => CsServiceTemporarilyUnavailable,
            140 => FeatureNotSupported,
            141 => SemanticErrorInTftOperation,
            142 => SyntacticalErrorInTftOperation,
            143 => UnknownPdpContext,
            144 => SemanticErrorsInPacketFilter,
            145 => SyntacticalErrorInPacketFilter,
            146 => PdpContextWithoutTftAlreadyActivated,
            147 => MulticastGroupMembershipTimeout,
            148 => GprsUnknown,
            149 => PdpAuthFailure,
            150 => InvalidMobileClass,
            151 => LastPdnDisconnectionNotAllowedLegacy,
            171 => LastPdnDisconnectionNotAllowed,
            172 => SemanticallyIncorrectMessage,
            173 => InvalidMandatoryInformation,
            174 => MessageTypeNotImplemented,
            175 => ConditionalIeError,
            176 => UnspecifiedProtocolError,
            177 => OperatorDeterminedBarring,
            178 => MaximumNumberOfBearersReached,
            179 => RequestedApnNotSupported,
            180 => RequestRejectedBcmViolation,
            181 => UnsupportedQciOr5QiValue,
            182 => UserDataViaControlPlaneCongested,
            183 => SmsProvidedViaGprsInRoutingArea,
            184 => InvalidPtiValue,
            185 => NoBearerActivated,
            186 => MessageNotCompatibleWithProtocolState,
            187 => RecoveryOnTimerExpiry,
            188 => InvalidTransactionIdValue,
            189 => ServiceOptionNotAuthorizedInPlmn,
            190 => NetworkFailureActivation,
            191 => ReactivationRequested,
            192 => Ipv4OnlyAllowed,
            193 => Ipv6OnlyAllowed,
            194 => SingleAddressBearersOnlyAllowed,
            195 => CollisionWithNetworkInitiatedRequest,
            196 => Ipv4V6OnlyAllowed,
            197 => NonIpOnlyAllowed,
            198 => BearerHandlingUnsupported,
            199 => ApnRestrictionIncompatible,
            200 => MultipleAccessToPdnConnectionNotAllowed,
            201 => EsmInformationNotReceived,
            202 => PdnConnectionNonexistent,
            203 => MultiplePdnConnectionSameApnNotAllowed,
            204 => SevereNetworkFailure,
            205 => InsufficientResourcesForSliceAndDnn,
            206 => UnsupportedSscMode,
            207 => InsufficientResourcesForSlice,
            208 => MessageTypeNotCompatibleWithProtocolState,
            209 => IeNotImplemented,
            210 => N1ModeNotAllowed,
            211 => RestrictedServiceArea,
            212 => LadnUnavailable,
            213 => MissingOrUnknownDnnInSlice,
            214 => NgksiAlreadyInUse,
            215 => PayloadNotForwarded,
            216 => Non3GppAccessTo5GcnNotAllowed,
            217 => ServingNetworkNotAuthorized,
            218 => DnnNotSupportedInSlice,
            219 => InsufficientUserPlaneResourcesForPduSessio,
            220 => OutOfLadnServiceArea,
            221 => PtiMismatch,
            222 => MaxDataRateForUserPlaneIntegrityTooLow,
            223 => SemanticErrorInQosOperation,
            224 => SyntacticalErrorInQosOperation,
            225 => InvalidMappedEpsBearerIdentity,
            226 => RedirectionTo5GcnRequired,
            227 => RedirectionToEpcRequired,
            228 => TemporarilyUnauthorizedForSnpn,
            229 => PermanentlyUnauthorizedForSnpn,
            230 => EthernetOnlyAllowed,
            231 => UnauthorizedForCag,
            232 => NoNetworkSlicesAvailable,
            233 => WirelineAccessAreaNotAllowed,
            _ => return None,
        })
    }

    /// Returns true if the error code is reserved (0-255), false otherwise.
    pub const fn is_reserved(self) -> bool {
        self.0 < 256
    }

    /// Returns true if the error code is manufacturer-specific (256-65535), false otherwise.
    pub const fn is_manufacturer_specific(self) -> bool {
        self.0 >= 256
    }
}

impl CmeError {
    pub const fn to_str(self) -> &'static str {
        use CmeError::*;
        match self {
            PhoneFailure => "Phone failure",
            NoConnection => "No connection to phone",
            LinkReserved => "Phone-adaptor link reserved",
            NotAllowed => "Operation not allowed",
            NotSupported => "Operation not supported",
            PhSimPin => "PH-SIM PIN required",
            PhFsimPin => "PH-FSIM PIN required",
            PhFsimPuk => "PH-FSIM PUK required",
            SimNotInserted => "SIM not inserted",
            SimPin => "SIM PIN required",
            SimPuk => "SIM PUK required",
            SimFailure => "SIM failure",
            SimBusy => "SIM busy",
            SimWrong => "SIM wrong",
            IncorrectPassword => "Incorrect password",
            SimPin2 => "SIM PIN2 required",
            SimPuk2 => "SIM PUK2 required",
            MemoryFull => "Memory full",
            InvalidIndex => "Invalid index",
            NotFound => "Not found",
            MemoryFailure => "Memory failure",
            TextTooLong => "Text string too long",
            InvalidChars => "Invalid characters in text string",
            DialStringTooLong => "Dial string too long",
            DialStringInvalid => "Invalid characters in dial string",
            NoNetwork => "No network service",
            NetworkTimeout => "Network timeout",
            NetworkNotAllowed => "Network not allowed - emergency calls only",
            NetworkPin => "Network personalization PIN required",
            NetworkPuk => "Network personalization PUK required",
            NetworkSubsetPin => "Network subset personalization PIN required",
            NetworkSubsetPuk => "Network subset personalization PUK required",
            ServicePin => "Service provider personalization PIN required",
            ServicePuk => "Service provider personalization PUK required",
            CorpPin => "Corporate personalization PIN required",
            CorpPuk => "Corporate personalization PUK required",
            HiddenKeyRequired => "Hidden key required",
            EapMethodNotSupported => "EAP method not supported",
            IncorrectParameters => "Incorrect parameters",
            CommandDisabled => "Command disabled",
            CommandAborted => "Command aborted",
            NotAttachedRestricted => "Not attached] restricted",
            NotAllowedEmergencyOnly => "Not allowed] emergency only",
            NotAllowedRestricted => "Not allowed] restricted",
            FixedDialNumberOnly => "Fixed dial number only",
            TemporarilyOutOfService => "Temporarily out of service",
            LanguageOrAlphabetNotSupported => "Language or alphabet not supported",
            UnexpectedDataValue => "Unexpected data value",
            SystemFailure => "System failure",
            DataMissing => "Data missing",
            CallBarred => "Call barred",
            MessageWaitingIndicationSubscriptionFailure => {
                "Message waiting indication subscription failure"
            }
            Unknown => "Unknown error",
            ImsiUnknownInHss => "IMSI unknown in HLR/HSS",
            IllegalUe => "Illegal MS/UE",
            ImsiUnknownInVlr => "IMSI unknown in VLR",
            ImeiNotAccepted => "IMEI not accepted",
            IllegalMe => "Illegal ME",
            PsServicesNotAllowed => "PS services not allowed",
            PsAndNonPsServicesNotAllowed => "PS and non-PS services not allowed",
            UeIdentityNotDerivedFromNetwork => "UE identity not derived from network",
            ImplicitlyDetached => "Implicitly detached",
            PlmnNotAllowed => "PLMN not allowed",
            AreaNotAllowed => "Location/tracking area not allowed",
            RoamingNotAllowedInArea => "Roaming not allowed in this location/tracking area",
            PsServicesNotAllowedInPlmn => "PS services not allowed in PLMN",
            NoCellsInArea => "No cells in location/tracking area",
            MscTemporarilyNotReachable => "MSC temporarily not reachable",
            NetworkFailureAttach => "Network failure (attach)",
            CsDomainUnavailable => "CS domain unavailable",
            EsmFailure => "ESM failure",
            Congestion => "Congestion",
            MbmsBearerCapabilitiesInsufficientForService => {
                "MBMS bearer capabilities insufficient for service"
            }
            NotAuthorizedForCsg => "Not authorized for CSG",
            InsufficientResources => "Insufficient resources",
            MissingOrUnknownApn => "Missing or unknown APN",
            UnknownPdpAddressOrType => "Unknown PDP address or type",
            UserAuthenticationFailed => "User authentication failed",
            ActivationRejectedByGgsnOrGw => "Activation rejected by GGSN or GW",
            ActivationRejectedUnspecified => "Activation rejected (unspecified)",
            ServiceOptionNotSupported => "Service option not supported",
            ServiceOptionNotSubscribed => "Requested service option not subscribed",
            ServiceOptionOutOfOrder => "Service option temporarily out of order",
            NsapiOrPtiAlreadyInUse => "NSAPI/PTI already in use",
            RegularDeactivation => "Regular deactivation",
            QosNotAccepted => "QoS not accepted",
            CallCannotBeIdentified => "Call cannot be identified",
            CsServiceTemporarilyUnavailable => "CS service temporarily unavailable",
            FeatureNotSupported => "Feature not supported",
            SemanticErrorInTftOperation => "Semantic error in TFT operation",
            SyntacticalErrorInTftOperation => "Syntactical error in TFT operation",
            UnknownPdpContext => "Unknown PDP context",
            SemanticErrorsInPacketFilter => "Semantic error in packet filter",
            SyntacticalErrorInPacketFilter => "Syntactical error in packet filter",
            PdpContextWithoutTftAlreadyActivated => "PDP context without TFT already activated",
            MulticastGroupMembershipTimeout => "Multicast group membership timeout",
            GprsUnknown => "Unspecified GPRS error",
            PdpAuthFailure => "PDP authentication failure",
            InvalidMobileClass => "Invalid mobile class",
            LastPdnDisconnectionNotAllowedLegacy => "Last PDN disconnection not allowed (legacy)",
            LastPdnDisconnectionNotAllowed => "Last PDN disconnection not allowed",
            SemanticallyIncorrectMessage => "Semantically incorrect message",
            InvalidMandatoryInformation => "Invalid mandatory information",
            MessageTypeNotImplemented => "Message type not implemented",
            ConditionalIeError => "Conditional IE error",
            UnspecifiedProtocolError => "Unspecified protocol error",
            OperatorDeterminedBarring => "Operator determined barring",
            MaximumNumberOfBearersReached => "Maximum number of PDP/bearer contexts reached",
            RequestedApnNotSupported => "Requested APN not supported",
            RequestRejectedBcmViolation => "Rejected BCM violation",
            UnsupportedQciOr5QiValue => "Unsupported QCI/5QI value",
            UserDataViaControlPlaneCongested => "User data via control plane congested",
            SmsProvidedViaGprsInRoutingArea => "SMS provided via GPRS in routing area",
            InvalidPtiValue => "Invalid PTI value",
            NoBearerActivated => "No bearer activated",
            MessageNotCompatibleWithProtocolState => "Message not compatible with protocol state",
            RecoveryOnTimerExpiry => "Recovery on timer expiry",
            InvalidTransactionIdValue => "Invalid transaction ID value",
            ServiceOptionNotAuthorizedInPlmn => "Service option not authorized in PLMN",
            NetworkFailureActivation => "Network failure (activation)",
            ReactivationRequested => "Reactivation requested",
            Ipv4OnlyAllowed => "IPv4 only allowed",
            Ipv6OnlyAllowed => "IPv6 only allowed",
            SingleAddressBearersOnlyAllowed => "Single address bearers only allowed",
            CollisionWithNetworkInitiatedRequest => "Collision with network initiated request",
            Ipv4V6OnlyAllowed => "IPv4v6 only allowed",
            NonIpOnlyAllowed => "Non-IP only allowed",
            BearerHandlingUnsupported => "Bearer handling unsupported",
            ApnRestrictionIncompatible => "APN restriction incompatible",
            MultipleAccessToPdnConnectionNotAllowed => {
                "Multiple access to PDN connection not allowed"
            }
            EsmInformationNotReceived => "ESM information not received",
            PdnConnectionNonexistent => "PDN connection nonexistent",
            MultiplePdnConnectionSameApnNotAllowed => {
                "Multiple PDN connection to same APN not allowed"
            }
            SevereNetworkFailure => "Severe network failure",
            InsufficientResourcesForSliceAndDnn => "Insufficient resources for slice and DNN",
            UnsupportedSscMode => "Unsupported SSC mode",
            InsufficientResourcesForSlice => "Insufficient resources for slice",
            MessageTypeNotCompatibleWithProtocolState => {
                "Message type not compatible with protocol state"
            }
            IeNotImplemented => "IE not implemented",
            N1ModeNotAllowed => "N1 mode not allowed",
            RestrictedServiceArea => "Restricted service area",
            LadnUnavailable => "LADN unavailable",
            MissingOrUnknownDnnInSlice => "Missing or unknown DNN in slice",
            NgksiAlreadyInUse => "ngKSI already in use",
            PayloadNotForwarded => "Payload not forwarded",
            Non3GppAccessTo5GcnNotAllowed => "Non-3GPP access to 5GCN not allowed",
            ServingNetworkNotAuthorized => "Serving network not authorized",
            DnnNotSupportedInSlice => "DNN not supported in slice",
            InsufficientUserPlaneResourcesForPduSessio => {
                "Insufficient user plane resources for PDU session"
            }
            OutOfLadnServiceArea => "Out of LADN service area",
            PtiMismatch => "PTI mismatch",
            MaxDataRateForUserPlaneIntegrityTooLow => {
                "Max data rate for user plane integrity too low"
            }
            SemanticErrorInQosOperation => "Semantic error in QoS operation",
            SyntacticalErrorInQosOperation => "Syntactical error in QoS operation",
            InvalidMappedEpsBearerIdentity => "Invalid mapped EPS bearer identity",
            RedirectionTo5GcnRequired => "Redirection to 5GCN required",
            RedirectionToEpcRequired => "Redirection to EPC required",
            TemporarilyUnauthorizedForSnpn => "Temporarily unauthorized for SNPN",
            PermanentlyUnauthorizedForSnpn => "Permanently unauthorized for SNPN",
            EthernetOnlyAllowed => "Ethernet only allowed",
            UnauthorizedForCag => "Unauthorized for CAG",
            NoNetworkSlicesAvailable => "No network slices available",
            WirelineAccessAreaNotAllowed => "Wireline access area not allowed",
        }
    }
}

impl From<u16> for RawCmeError {
    fn from(v: u16) -> Self {
        Self(v)
    }
}

impl From<RawCmeError> for u16 {
    fn from(error: RawCmeError) -> Self {
        error.0
    }
}

impl PartialEq<u16> for RawCmeError {
    fn eq(&self, other: &u16) -> bool {
        self.0 == *other
    }
}

impl PartialEq<RawCmeError> for u16 {
    fn eq(&self, other: &RawCmeError) -> bool {
        *self == other.0
    }
}

impl From<CmeError> for RawCmeError {
    fn from(error: CmeError) -> Self {
        Self::from_known(error)
    }
}

impl From<CmeError> for u16 {
    fn from(error: CmeError) -> Self {
        error as u16
    }
}

impl TryFrom<RawCmeError> for CmeError {
    type Error = RawCmeError;

    fn try_from(error: RawCmeError) -> Result<Self, Self::Error> {
        error.to_known().ok_or(error)
    }
}

impl TryFrom<u16> for CmeError {
    type Error = RawCmeError;

    fn try_from(error: u16) -> Result<Self, Self::Error> {
        RawCmeError(error).try_into()
    }
}

#[cfg(feature = "string_errors")]
impl CmeError {
    pub const fn from_msg(s: &[u8]) -> Self {
        use CmeError::*;
        // FIXME:
        match s {
            b"Phone failure" => PhoneFailure,
            b"No connection to phone" => NoConnection,
            b"Phone-adaptor link reserved" => LinkReserved,
            b"Operation not allowed" => NotAllowed,
            b"Operation not supported" => NotSupported,
            b"SIM not inserted" => SimNotInserted,
            b"SIM PIN required" => SimPin,
            b"SIM PUK required" => SimPuk,
            b"SIM failure" => SimFailure,
            b"SIM busy" => SimBusy,
            b"SIM wrong" => SimWrong,
            b"Incorrect password" => IncorrectPassword,
            b"Not found" => NotFound,
            b"No network service" => NoNetwork,
            b"Network timeout" => NetworkTimeout,
            b"Incorrect parameters" => IncorrectParameters,
            _ => Unknown,
        }
    }
}

#[cfg(feature = "string_errors")]
impl RawCmeError {
    pub const fn from_msg(s: &[u8]) -> Self {
        Self(CmeError::from_msg(s) as u16)
    }
}

impl core::fmt::Display for CmeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.to_str().fmt(f)
    }
}

impl core::fmt::Display for RawCmeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.to_known() {
            Some(error) => error.fmt(f),
            None if self.is_reserved() => write!(f, "Unknown reserved error {}", self.0),
            None => write!(f, "Manufacturer specific error {}", self.0),
        }
    }
}

#[cfg(feature = "defmt")]
impl<'a> defmt::Format for RawCmeError {
    fn format(&self, f: defmt::Formatter) {
        match self.to_known() {
            Some(error) => defmt::write!(f, "{}", error),
            None if self.is_reserved() => defmt::write!(f, "Unknown reserved error {}", self.0),
            None => defmt::write!(f, "Manufacturer specific error {}", self.0),
        }
    }
}
