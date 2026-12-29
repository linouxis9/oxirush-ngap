//! Build node and cell identities, slice identifiers and UE security capabilities.
//!
//! Use the same PLMN and gNB ID for the global node identity and the cells it serves.
//! In this example the three-digit MNC is 410 and the tracking area code is 42.
//!
//! ```
//! use oxirush_ngap::helpers::{global_gnb_id, nr_cgi};
//! use oxirush_ngap::identity::{Plmn, Tai5gs};
//! use oxirush_ngap::ngap::TAI;
//!
//! let network = Plmn::new("310", "410")?;
//! let node = global_gnb_id(network, 0x123456, 24)?;
//! let cell = nr_cgi(network, 0x123456, 24, 1)?;
//! let area = TAI::from(Tai5gs::new(network, 42)?);
//! assert_eq!(node.plmn_identity, cell.plmn_identity);
//! assert_eq!(area.tac.0, [0, 0, 42]);
//! # Ok::<(), oxirush_ngap::Error>(())
//! ```
//!
//! # Identities
//!
//! The types of [`identity`] convert to the types of the bindings. An IE of
//! [`build_ngap!`](crate::build_ngap) takes both. A `new` function takes a [`Plmn`] too. For
//! another identity, write `area.into()`.
//!
//! | From | To | Back with |
//! |---|---|---|
//! | [`Plmn`] | [`PLMNIdentity`] | `Plmn::try_from` |
//! | [`Tai5gs`] | [`TAI`] | `Tai5gs::try_from` |
//! | [`STmsi5g`] | [`FiveGSTMSI`] | `STmsi5g::try_from` |
//! | [`Guti5g`] | [`GUAMI`] | |
//! | [`PduSessionId`] | [`PDUSessionID`] | `PduSessionId::from` |
//! | [`EpsBearerId`] | [`ERABID`] | `EpsBearerId::try_from` |
//! | `u32` | [`GTPTEID`], [`FiveGTMSI`] | `u32::from` |
//!
//! When the MNC has three digits, NGAP and NAS place those digits differently.
//! The PLMN 310-410 encodes as `13 40 01` in NGAP (TS 38.413 §9.3.3.5) and
//! `13 00 14` in NAS.

use oxirush_aper::{BitString, Bits};
use oxirush_utils::identity::{self, EpsBearerId, Guti5g, PduSessionId, Plmn, STmsi5g, Tai5gs};

use crate::ngap::*;
use crate::{Error, ErrorKind};

fn fits(what: &str, value: u64, bits: u32) -> Result<u64, Error> {
    if value >> bits != 0 {
        return Err(Error::new(
            ErrorKind::Argument,
            format!("{what} {value} does not fit in {bits} bits"),
        ));
    }
    Ok(value)
}

/// Creates the identity of an AMF (GUAMI).
///
/// `region_id` has 8 bits, `set_id` has 10, and `pointer` has 6.
///
/// # Errors
///
/// Returns [`ErrorKind::Argument`] if `set_id` or `pointer` does not fit.
///
/// # Examples
///
/// ```
/// use oxirush_ngap::helpers::guami;
/// use oxirush_ngap::identity::Plmn;
///
/// // AMF Region 1, AMF Set 1 and AMF Pointer 0, in PLMN 208-93
/// let network = Plmn::new("208", "93")?;
/// let amf = guami(network, 1, 1, 0)?;
/// assert_eq!(amf.amf_region_id.0.value(), 1);
/// assert_eq!((amf.amf_set_id.0.value(), amf.amf_set_id.0.len()), (1, 10));
/// assert_eq!((amf.amf_pointer.0.value(), amf.amf_pointer.0.len()), (0, 6));
///
/// // An AMF Set ID of 11 bits
/// let error = guami(network, 1, 1024, 0).unwrap_err();
/// assert_eq!(error.to_string(), "the AMF Set ID 1024 does not fit in 10 bits");
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
pub fn guami(
    plmn_identity: impl Into<PLMNIdentity>,
    region_id: u8,
    set_id: u16,
    pointer: u8,
) -> Result<GUAMI, Error> {
    let set_id = fits("the AMF Set ID", set_id.into(), 10)?;
    let pointer = fits("the AMF Pointer", pointer.into(), 6)?;
    Ok(GUAMI {
        plmn_identity: plmn_identity.into(),
        amf_region_id: AMFRegionID(Bits::from(region_id)),
        amf_set_id: AMFSetID(Bits::low(set_id, 10)),
        amf_pointer: AMFPointer(Bits::low(pointer, 6)),
        ie_extensions: None,
    })
}

fn checked_gnb_id(id: u32, length: u32) -> Result<u64, Error> {
    if !(22..=32).contains(&length) {
        return Err(Error::new(
            ErrorKind::Argument,
            format!("invalid gNB ID: expected 22 to 32 bits, found {length}"),
        ));
    }
    fits("the gNB ID", id.into(), length)
}

/// Creates the identity of an NR cell from its gNB and its number.
///
/// The gNB ID occupies the leftmost 22 to 32 bits of the 36-bit NR cell identity.
/// With `gnb_length` set to 24, the cell number has 12 bits.
///
/// # Errors
///
/// Returns [`ErrorKind::Argument`] if the gNB ID has an invalid length or either
/// number exceeds its assigned width.
///
/// # Examples
///
/// ```
/// use oxirush_ngap::helpers::nr_cgi;
/// use oxirush_ngap::identity::Plmn;
///
/// // Cell 1 of the gNB 0x123456
/// let network = Plmn::new("208", "93")?;
/// let cell = nr_cgi(network, 0x123456, 24, 1)?;
/// assert_eq!(cell.nr_cell_identity.0.value(), 0x1234_5600_1);
///
/// // A cell number of 13 bits
/// let error = nr_cgi(network, 0x123456, 24, 0x1000).unwrap_err();
/// assert_eq!(error.to_string(), "the cell number 4096 does not fit in 12 bits");
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
pub fn nr_cgi(
    plmn_identity: impl Into<PLMNIdentity>,
    gnb_id: u32,
    gnb_length: u32,
    cell_id: u16,
) -> Result<NRCGI, Error> {
    let gnb_id = checked_gnb_id(gnb_id, gnb_length)?;
    let cell_id = fits("the cell number", cell_id.into(), 36 - gnb_length)?;
    let nci = (gnb_id << (36 - gnb_length)) | cell_id;
    Ok(NRCGI {
        plmn_identity: plmn_identity.into(),
        nr_cell_identity: NRCellIdentity(Bits::low(nci, 36)),
        ie_extensions: None,
    })
}

/// Creates the identity of a gNB from its PLMN and its number.
///
/// `gnb_length` is the length of the gNB ID in bits, from 22 to 32.
///
/// # Errors
///
/// Returns [`ErrorKind::Argument`] if `gnb_length` is not from 22 to 32, or `gnb_id` does not fit in
/// `gnb_length` bits.
pub fn global_gnb_id(
    plmn_identity: impl Into<PLMNIdentity>,
    gnb_id: u32,
    gnb_length: u32,
) -> Result<GlobalGNBID, Error> {
    let gnb_id = checked_gnb_id(gnb_id, gnb_length)?;
    Ok(GlobalGNBID {
        plmn_identity: plmn_identity.into(),
        gnb_id: GNBID::gNB_ID(Bits::low(gnb_id, gnb_length as usize)),
        ie_extensions: None,
    })
}

/// Creates the identity of an LTE cell from its ng-eNB and its number.
///
/// The ng-eNB ID occupies the leftmost bits of the 28-bit cell identity
/// (TS 38.413 §§9.3.1.8–9). The cell number occupies the remaining bits.
///
/// | ng-eNB ID | Its length | Bits for the cell number |
/// |---|---|---|
/// | Macro | 20 | 8 |
/// | Short macro | 18 | 10 |
/// | Long macro | 21 | 7 |
///
/// # Errors
///
/// Returns [`ErrorKind::Argument`] if the ng-eNB ID has the wrong width or is
/// an extension, or if the cell number exceeds the remaining bits.
///
/// # Examples
///
/// ```
/// use oxirush_ngap::helpers::eutra_cgi;
/// use oxirush_ngap::{Bits, identity::Plmn, ngap::NgENBID};
///
/// let network = Plmn::new("208", "93")?;
/// // Cell 7 of the macro ng-eNB 0x12345
/// let ng_enb = NgENBID::macroNgENB_ID(Bits::new(0x12345, 20)?);
/// let cell = eutra_cgi(network, &ng_enb, 7)?;
/// assert_eq!(cell.eutra_cell_identity.0.value(), 0x1234_507);
///
/// // A cell number of 9 bits
/// let error = eutra_cgi(network, &ng_enb, 0x100).unwrap_err();
/// assert_eq!(error.to_string(), "the cell number 256 does not fit in 8 bits");
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
pub fn eutra_cgi(
    plmn_identity: impl Into<PLMNIdentity>,
    ng_enb_id: &NgENBID,
    cell_id: u16,
) -> Result<EUTRACGI, Error> {
    let (id, name, bits) = match ng_enb_id {
        NgENBID::macroNgENB_ID(id) => (id, "macroNgENB-ID", 20),
        NgENBID::shortMacroNgENB_ID(id) => (id, "shortMacroNgENB-ID", 18),
        NgENBID::longMacroNgENB_ID(id) => (id, "longMacroNgENB-ID", 21),
        NgENBID::choice_Extensions(_) => {
            return Err(Error::new(
                ErrorKind::Argument,
                "an ng-eNB ID of an extension has no bits of an E-UTRA Cell Identity",
            ));
        }
    };
    if id.len() != bits as usize {
        return Err(Error::new(
            ErrorKind::Argument,
            format!("invalid {name}: expected {bits} bits, found {}", id.len()),
        ));
    }
    let cell_id = fits("the cell number", cell_id.into(), 28 - bits)?;
    let eci = (id.value() << (28 - bits)) | cell_id;
    Ok(EUTRACGI {
        plmn_identity: plmn_identity.into(),
        eutra_cell_identity: EUTRACellIdentity(Bits::low(eci, 28)),
        ie_extensions: None,
    })
}

/// Creates the identity of a network slice (S-NSSAI).
///
/// `sst` is its type, such as 1 for mobile broadband. `sd` tells slices of the same type
/// apart.
///
/// # Examples
///
/// ```
/// use oxirush_ngap::helpers::s_nssai;
///
/// // With a differentiator, and without
/// let slice = s_nssai(1, Some([0x00, 0x00, 0xff]));
/// assert_eq!((slice.sst.0, slice.sd.map(|sd| sd.0)), ([1], Some([0x00, 0x00, 0xff])));
/// assert_eq!(s_nssai(1, None).sd, None);
/// ```
pub fn s_nssai(sst: u8, sd: Option<[u8; 3]>) -> SNSSAI {
    SNSSAI {
        sst: SST([sst]),
        sd: sd.map(SD),
        ie_extensions: None,
    }
}

/// Creates the security capabilities of a UE from its NAS message.
///
/// `nas` is the value of the NAS IE "UE security capability" (TS 24.501 §9.11.3.54),
/// without its type and length. The first four octets each describe algorithms 0 to 7.
///
/// | Octet | Algorithms |
/// |---|---|
/// | 1 | 5G encryption (NEA) |
/// | 2 | 5G integrity (NIA) |
/// | 3 | EPS encryption (EEA) |
/// | 4 | EPS integrity (EIA) |
///
/// Validate the NAS IE length before calling this function. Each missing octet
/// produces a zero bitmap. The helper ignores octets beyond the fourth.
///
/// Each NGAP bitmap has 16 bits. The first bit represents algorithm 1.
/// Algorithm 0 has no bit in NGAP (TS 38.413 §9.3.1.86).
///
/// # Examples
///
/// ```
/// use oxirush_ngap::helpers::ue_security_capabilities;
///
/// let capabilities = ue_security_capabilities(&[0xf0, 0x20, 0x80, 0x40]);
/// assert_eq!(capabilities.nr_encryption_algorithms.0.as_octets(), [0xe0, 0x00]);
/// assert_eq!(capabilities.nr_integrity_protection_algorithms.0.as_octets(), [0x40, 0x00]);
/// assert_eq!(capabilities.eutra_integrity_protection_algorithms.0.as_octets(), [0x80, 0x00]);
/// ```
pub fn ue_security_capabilities(nas: &[u8]) -> UESecurityCapabilities<'static> {
    let bitmap = |octet: usize| BitString::from([nas.get(octet).copied().unwrap_or(0) << 1, 0]);
    UESecurityCapabilities {
        nr_encryption_algorithms: NRencryptionAlgorithms(bitmap(0)),
        nr_integrity_protection_algorithms: NRintegrityProtectionAlgorithms(bitmap(1)),
        eutra_encryption_algorithms: EUTRAencryptionAlgorithms(bitmap(2)),
        eutra_integrity_protection_algorithms: EUTRAintegrityProtectionAlgorithms(bitmap(3)),
        ie_extensions: None,
    }
}

/// Fails if the PLMN identity has a digit that is not decimal.
impl TryFrom<TAI> for Tai5gs {
    type Error = identity::Error;

    fn try_from(area: TAI) -> Result<Self, Self::Error> {
        let plmn = Plmn::try_from(area.plmn_identity)?;
        Ok(Self::from_tac_octets(plmn, area.tac.0))
    }
}

impl From<Tai5gs> for TAI {
    fn from(area: Tai5gs) -> Self {
        let [_, tac @ ..] = area.tac().to_be_bytes();
        Self::new(area.plmn(), tac)
    }
}

impl From<STmsi5g> for FiveGSTMSI {
    fn from(id: STmsi5g) -> Self {
        let set_id = AMFSetID(Bits::low(id.amf_set_id().into(), 10));
        let pointer = AMFPointer(Bits::low(id.amf_pointer().into(), 6));
        Self::new(set_id, pointer, id.tmsi())
    }
}

/// Fails if a value has more than the 10 bits of the AMF Set ID or the 6 of the AMF Pointer. A
/// decoded value never has.
impl TryFrom<FiveGSTMSI> for STmsi5g {
    type Error = identity::Error;

    fn try_from(id: FiveGSTMSI) -> Result<Self, Self::Error> {
        let set_id = id.amf_set_id.0.value().try_into().unwrap_or(u16::MAX);
        let pointer = id.amf_pointer.0.value().try_into().unwrap_or(u8::MAX);
        Self::new(set_id, pointer, id.five_g_tmsi.into())
    }
}

/// The AMF that assigned the 5G-GUTI.
impl From<Guti5g> for GUAMI {
    fn from(id: Guti5g) -> Self {
        Self {
            plmn_identity: id.plmn().into(),
            amf_region_id: AMFRegionID(Bits::from(id.amf_region_id())),
            amf_set_id: AMFSetID(Bits::low(id.amf_set_id().into(), 10)),
            amf_pointer: AMFPointer(Bits::low(id.amf_pointer().into(), 6)),
            ie_extensions: None,
        }
    }
}

impl From<PduSessionId> for PDUSessionID {
    fn from(session: PduSessionId) -> Self {
        Self(session.0)
    }
}

impl From<PDUSessionID> for PduSessionId {
    fn from(id: PDUSessionID) -> Self {
        Self(id.0)
    }
}

impl From<EpsBearerId> for ERABID {
    fn from(bearer: EpsBearerId) -> Self {
        Self(bearer.0.into())
    }
}

/// Fails if the number does not fit in the 8 bits of an [`EpsBearerId`]. The type of the
/// E-RAB ID is extensible, so a peer can send such a number.
impl TryFrom<ERABID> for EpsBearerId {
    type Error = Error;

    fn try_from(id: ERABID) -> Result<Self, Error> {
        Ok(Self(fits("the E-RAB ID", id.0, 8)? as u8))
    }
}

impl TimeToWait {
    /// Returns the time in seconds.
    ///
    /// After a failure with this IE, wait at least this long before you send the request
    /// again (TS 38.413 §9.3.1.56).
    ///
    /// # Examples
    ///
    /// ```
    /// use oxirush_ngap::ngap::TimeToWait;
    /// use std::time::Duration;
    ///
    /// let wait = Duration::from_secs(TimeToWait::v10s.seconds());
    /// assert_eq!(wait, Duration::from_secs(10));
    /// ```
    pub fn seconds(self) -> u64 {
        match self {
            Self::v1s => 1,
            Self::v2s => 2,
            Self::v5s => 5,
            Self::v10s => 10,
            Self::v20s => 20,
            Self::v60s => 60,
        }
    }
}
