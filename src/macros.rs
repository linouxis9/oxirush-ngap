//! Read, build and change messages by the names of their IEs.
//!
//! | To | Use |
//! |---|---|
//! | Read IEs | [`extract_ngap_ies!`](crate::extract_ngap_ies) |
//! | Build a message | [`build_ngap!`](crate::build_ngap) |
//! | Build one IE | [`Ie::field`](crate::Ie::field) or [`Ie::field_of`](crate::Ie::field_of) |
//! | Change one IE | `set_ie` or `put_ie` |
//!
//! # Names of the IEs
//!
//! The name of an IE is its ASN.1 name without `id-`, and with `_` for `-`. For example,
//! `id-AMF-UE-NGAP-ID` is `AMF_UE_NGAP_ID`.
//!
//! The name of its type can be different. For example, the type of the IE
//! `SONConfigurationTransferDL` is `SONConfigurationTransfer`:
//!
//! ```
//! use oxirush_ngap::{Ie, ie, ngap::*};
//!
//! fn downlink(transfer: SONConfigurationTransfer) -> Result<ProtocolIEField, oxirush_ngap::Error> {
//!     ie::SONConfigurationTransferDL::field(Criticality::Ignore, transfer)
//! }
//! ```
//!
//! The name of the type does not compile here:
//!
//! ```compile_fail
//! use oxirush_ngap::{Ie, ie, ngap::*};
//!
//! fn downlink(transfer: SONConfigurationTransfer) -> Result<ProtocolIEField, oxirush_ngap::Error> {
//!     ie::SONConfigurationTransfer::field(Criticality::Ignore, transfer)
//! }
//! ```
//!
//! # Build one IE
//!
//! `field` takes the criticality. `field_of` uses the criticality that the specification
//! gives the IE in a message or a transfer:
//!
//! ```
//! use oxirush_ngap::{Ie, ie, ngap::*};
//!
//! let ie = ie::AMF_UE_NGAP_ID::field(Criticality::Reject, 1)?;
//! assert_eq!(ie.criticality, Criticality::Reject);
//! let ie = ie::AMF_UE_NGAP_ID::field_of::<UEContextReleaseRequest>(1)?;
//! assert_eq!(ie.criticality, Criticality::Reject);
//! # Ok::<(), oxirush_ngap::Error>(())
//! ```
//!
//! # Change one IE
//!
//! Messages and IE-based transfers provide `set_ie` and `put_ie`. PDUs provide `put_ie`.
//!
//! | The message | `set_ie::<T>(value)` | `put_ie::<T>(value)` |
//! |---|---|---|
//! | has the IE | Changes the value, and returns `true` | Changes the value |
//! | does not have the IE | Returns `false` | Adds the IE |
//! | cannot have the IE, and does not have it | Returns `false` | Returns an error (`Argument`) |
//!
//! A changed IE keeps its criticality and its position. A new IE gets those of the
//! specification. If the message has the IE twice, only the first one changes.
//!
//! Both return an error (`Encode`) if the value does not encode.
//!
//! ```
//! use oxirush_ngap::{Ie, ie, ngap::*};
//!
//! let mut message = UplinkNASTransport { protocol_ies: ProtocolIEContainer(vec![
//!     ie::AMF_UE_NGAP_ID::field(Criticality::Reject, 1)?,
//! ]) };
//! assert_eq!(message.set_ie::<ie::AMF_UE_NGAP_ID>(42), Ok(true));
//!
//! // The message has no RAN UE NGAP ID
//! assert_eq!(message.set_ie::<ie::RAN_UE_NGAP_ID>(7), Ok(false));
//! message.put_ie::<ie::RAN_UE_NGAP_ID>(7)?;
//! assert_eq!(message.protocol_ies.0.len(), 2);
//! # Ok::<(), oxirush_ngap::Error>(())
//! ```

/// Reads IEs into variables, by name.
///
/// ```text
/// extract_ngap_ies!(source, Message,
///     KEYWORD variable: Type = IE_NAME(value),
///     KEYWORD variable: Type = IE_NAME(value) => expression,
/// );
/// ```
///
/// `source` is a PDU, a message or an IE-based transfer. `Message` is the type of the message or
/// the transfer. Each line reads one IE:
///
/// - Without `=>`, `Type` is the type of the IE. If that type wraps one value, the type
///   of the value works too, such as `u64` for an identifier.
/// - With `=>`, the variable is the result of the expression.
///
/// The keyword says what happens if the IE is missing or wrong:
///
/// | Keyword | Variable | The IE is missing | The IE does not decode |
/// |---|---|---|---|
/// | `req` | `Type` | Error `MissingIe` | Error `UndecodableIe` |
/// | `opt` | `Option<Type>` | `None` | Error `UndecodableIe` |
/// | `lax` | `Option<Type>` | `None` | `None` |
///
/// Use `lax` only if a missing or undecodable IE can produce the same result.
/// The macro does not check criticality. Check the message first when acting
/// as a receiver.
///
/// For an unrecognized IE, `ignore` allows the procedure to continue. With
/// `notify`, also report the IE. With `reject`, reject the procedure
/// (TS 38.413 §10.3.4.2). Transfer syntax errors follow §10.2.
///
/// The compiler checks that the specified IE belongs to the message. Use
/// `pdu.opt_ie::<T>()` to look for an IE outside the message definition.
///
/// Only the requested IEs are decoded. The macro reads the first occurrence
/// of each IE. Use `ies::<T>()` to read all occurrences.
///
/// Values can borrow bytes from the source. Use `into_owned()` to keep them.
///
/// # Errors
///
/// The macro returns an error from the enclosing function, as `?` does. The function
/// must return a `Result` whose error implements `From<Error>`.
///
/// A call with only `lax` fields propagates no errors. Check `kind()` first,
/// since a different message leaves every field `None`.
///
/// - `MissingIe`: an IE with `req` is missing.
/// - `UndecodableIe`: an IE with `req` or `opt` does not decode.
/// - `WrongMessage`: the PDU has another message.
/// - `Decode`: the list of IEs cannot be read, for example because the octets end too
///   early.
///
/// [`Error::ie`](crate::Error::ie) identifies the affected IE, if any.
///
/// # Examples
///
/// ```
/// use oxirush_ngap::{Error, build_ngap, extract_ngap_ies, ngap::*};
///
/// fn released(pdu: &NGAPPDU<'_>) -> Result<(u64, bool, Option<u32>), Error> {
///     let message: UEContextReleaseRequest = pdu.decode_value()?;
///     extract_ngap_ies!(message, UEContextReleaseRequest,
///         // The number in the identifier
///         req amf: u64 = AMF_UE_NGAP_ID(id),
///         // The result of an expression
///         req inactive: bool = Cause(cause) =>
///             cause == Cause::radioNetwork(CauseRadioNetwork::user_inactivity),
///         // An optional IE
///         opt sessions: u32 = PDUSessionResourceListCxtRelReq(list) => list.0.len() as u32,
///     );
///     Ok((amf, inactive, sessions))
/// }
///
/// let pdu = build_ngap!(UEContextReleaseRequest,
///     AMF_UE_NGAP_ID(1),
///     RAN_UE_NGAP_ID(7),
///     Cause(CauseRadioNetwork::user_inactivity),
/// )?;
/// assert_eq!(released(&pdu)?, (1, true, None));
/// # Ok::<(), Error>(())
/// ```
///
/// A `lax` variable becomes `None` when the IE does not decode.
///
/// ```
/// use oxirush_ngap::{extract_ngap_ies, ngap::*};
///
/// // Returns the cause, if the message has one that decodes
/// fn cause(pdu: &NGAPPDU<'_>) -> Result<Option<Cause>, oxirush_ngap::Error> {
///     extract_ngap_ies!(pdu, UEContextReleaseRequest,
///         lax cause: Cause = Cause(value),
///     );
///     Ok(cause)
/// }
///
/// // A UE CONTEXT RELEASE REQUEST, then the same message with a wrong Cause
/// let good = hex::decode("002a4015000003000a0002002a005500020007000f40020500")?;
/// let wrong = hex::decode("002a4015000003000a0002002a005500020007000f4002e500")?;
/// let inactive = Cause::radioNetwork(CauseRadioNetwork::user_inactivity);
/// assert_eq!(cause(&NGAPPDU::decode(&good)?)?, Some(inactive));
/// assert_eq!(cause(&NGAPPDU::decode(&wrong)?)?, None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The following fragment demonstrates required and optional fields.
///
/// ```
/// use oxirush_ngap::{Error, ErrorKind, Ie, extract_ngap_ies, ie, ngap::*};
///
/// fn handle(msg: &UplinkNASTransport) -> Result<Vec<u8>, Error> {
///     extract_ngap_ies!(msg, UplinkNASTransport,
///         req amf_id: u64 = AMF_UE_NGAP_ID(id),
///         req nas_pdu: Vec<u8> = NAS_PDU(pdu) => pdu.0.to_vec(),
///         opt ran_id: u32 = RAN_UE_NGAP_ID(id),
///     );
///     let _ = (amf_id, ran_id);
///     Ok(nas_pdu)
/// }
///
/// let mut message = UplinkNASTransport { protocol_ies: ProtocolIEContainer(vec![
///     ie::AMF_UE_NGAP_ID::field(Criticality::Reject, 1)?,
///     ie::NAS_PDU::field(Criticality::Reject, vec![0x7e, 0x00])?,
/// ]) };
/// assert_eq!(handle(&message)?, [0x7e, 0x00]);
///
/// // Without the NAS-PDU
/// message.protocol_ies.0.pop();
/// assert_eq!(handle(&message).unwrap_err().kind(), ErrorKind::MissingIe);
/// # Ok::<(), Error>(())
/// ```
///
/// A UE CONTEXT RELEASE REQUEST cannot contain a TimeToWait IE.
///
/// ```compile_fail
/// use oxirush_ngap::{Error, extract_ngap_ies, ngap::*};
///
/// fn time_to_wait(pdu: &NGAPPDU<'_>) -> Result<Option<TimeToWait>, Error> {
///     extract_ngap_ies!(pdu, UEContextReleaseRequest,
///         opt wait: TimeToWait = TimeToWait(wait),
///     );
///     Ok(wait)
/// }
/// ```
#[macro_export]
macro_rules! extract_ngap_ies {
    ($($arguments:tt)*) => {
        $crate::aper::__extract_ies!($crate, ngap, $($arguments)*)
    };
}

/// Builds a PDU, or a transfer that is a list of IEs, from the names and the values of its IEs.
///
/// ```text
/// build_ngap!(Message,
///     IE_NAME(value),
///     OPT IE_NAME(option),
///     IGNORE IE_NAME(value),
/// )
/// ```
///
/// `Message` is the type of the message. It gives the PDU its procedure code and its
/// direction. The macro returns a `Result<NGAPPDU<'static>, Error>`.
///
/// With the type of a transfer, the macro returns a `Result<Containing<'static, Transfer>, Error>`,
/// for the field that contains it. A transfer has no criticality.
///
/// | Write | To |
/// |---|---|
/// | `Name(value)` | Add an IE with the criticality of the specification |
/// | `OPT Name(option)` | Add an IE if the `Option` has a value |
/// | `REJECT`, `IGNORE` or `NOTIFY` before an IE | Add the IE with this criticality |
/// | `REJECT`, `IGNORE` or `NOTIFY` before the message | Give the PDU this criticality |
///
/// A value is converted with `into()`: write a number, a text, a `Vec` for a list, or the
/// value of one alternative for a CHOICE.
///
/// The IEs are in the order of the call. An IE that the message cannot have does not
/// compile without a criticality. If you write one, `check()` reports the IE.
///
/// # Errors
///
/// `Encode`: a value does not encode, such as an integer outside its constraint.
///
/// Extensible constraints can encode values outside the current root.
/// `check()` reports these values.
///
/// # Examples
///
/// ```
/// use oxirush_ngap::{build_ngap, ngap::*};
///
/// let pdu = build_ngap!(UEContextReleaseRequest,
///     AMF_UE_NGAP_ID(42),
///     RAN_UE_NGAP_ID(7),
///     Cause(CauseRadioNetwork::user_inactivity),
/// )?;
/// // The PDU and each IE have the criticality of the specification
/// assert!(pdu.check()?.is_empty());
/// assert_eq!(hex::encode(pdu.encode()?), "002a4015000003000a0002002a005500020007000f40020500");
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
///
/// With a criticality for the PDU and for each IE:
///
/// ```
/// use oxirush_ngap::{build_ngap, ngap::*};
///
/// let pdu = build_ngap!(IGNORE UEContextReleaseRequest,
///     REJECT AMF_UE_NGAP_ID(1),
///     REJECT RAN_UE_NGAP_ID(7),
///     IGNORE Cause(CauseRadioNetwork::user_inactivity),
/// )?;
/// assert_eq!(pdu.kind(), NgapPduKind::UEContextReleaseRequest);
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
///
/// The transfer of a PDU session:
///
/// ```
/// use oxirush_ngap::{build_ngap, helpers::s_nssai, ngap::*};
///
/// // A real transfer also has a tunnel and QoS flows
/// let transfer = build_ngap!(PDUSessionResourceSetupRequestTransfer,
///     PDUSessionType(PDUSessionType::ipv4),
/// )?;
/// let session = PDUSessionResourceSetupItemSUReq::new(1, s_nssai(1, None), transfer);
/// # Ok::<(), oxirush_ngap::Error>(())
/// ```
///
/// An IE that is there only if the option has a value:
///
/// ```
/// use oxirush_ngap::{Error, build_ngap, ie, ngap::*};
///
/// fn error_indication(ran_id: Option<u32>, cause: Cause) -> Result<NGAPPDU<'static>, Error> {
///     build_ngap!(ErrorIndication,
///         OPT RAN_UE_NGAP_ID(ran_id),
///         Cause(cause),
///     )
/// }
///
/// let cause = Cause::misc(CauseMisc::unspecified);
/// assert!(error_indication(None, cause.clone())?.opt_ie::<ie::RAN_UE_NGAP_ID>()?.is_none());
/// assert!(error_indication(Some(7), cause)?.opt_ie::<ie::RAN_UE_NGAP_ID>()?.is_some());
/// # Ok::<(), Error>(())
/// ```
///
/// A UE CONTEXT RELEASE REQUEST cannot contain a TimeToWait IE.
///
/// ```compile_fail
/// use oxirush_ngap::{build_ngap, ngap::*};
///
/// let pdu = build_ngap!(UEContextReleaseRequest, TimeToWait(TimeToWait::v10s));
/// ```
#[macro_export]
macro_rules! build_ngap {
    ($($arguments:tt)*) => {
        $crate::aper::__build!($crate, ngap, "build_ngap!", $($arguments)*)
    };
}
