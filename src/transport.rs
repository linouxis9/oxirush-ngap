/*
   OxiRush
   Copyright 2025-2026 Valentin D'Emmanuele

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

   http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

//! What a transport needs to know of a PDU: the numbers that IANA assigned, the UE of a
//! PDU and its SCTP stream.

use oxirush_aper::Presence;

use crate::ngap::{NGAPPDU, UENGAPIDs};
use crate::{Error, ErrorKind, Ie, Ngap, ie};

/// The SCTP payload protocol identifier of NGAP (TS 38.412 §7).
pub const PPID: u32 = 60;

/// The SCTP port of the AMF (TS 38.412 §7).
pub const PORT: u16 = 38412;

// The IEs with an identifier of the UE.
const UE_IDS: [u16; 3] = [
    ie::AMF_UE_NGAP_ID::ID,
    ie::RAN_UE_NGAP_ID::ID,
    ie::UE_NGAP_IDs::ID,
];

/// The identifiers of a UE that a PDU has. [`NGAPPDU::ue_ids`] returns them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UeIds {
    /// The AMF UE NGAP ID, which the AMF assigns.
    pub amf: Option<u64>,
    /// The RAN UE NGAP ID, which the NG-RAN node assigns.
    pub ran: Option<u32>,
}

/// The node that sends a PDU.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sender {
    /// The AMF.
    Amf,
    /// The NG-RAN node.
    Ran,
}

impl NGAPPDU<'_> {
    /// Returns the identifiers of the UE that this PDU names.
    ///
    /// An identifier is `None` if the PDU does not have it, or if it does not decode.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxirush_ngap::{UeIds, build_ngap, ngap::*};
    ///
    /// let pdu = build_ngap!(UEContextReleaseCommand,
    ///     UE_NGAP_IDs(UENGAPIDPair {
    ///         amf_ue_ngap_id: AMFUENGAPID(42),
    ///         ran_ue_ngap_id: RANUENGAPID(7),
    ///         ie_extensions: None,
    ///     }),
    ///     Cause(CauseNas::normal_release),
    /// )?;
    /// assert_eq!(pdu.ue_ids(), UeIds { amf: Some(42), ran: Some(7) });
    /// # Ok::<(), oxirush_ngap::Error>(())
    /// ```
    pub fn ue_ids(&self) -> UeIds {
        let ids = UeIds {
            amf: (self.opt_ie::<ie::AMF_UE_NGAP_ID>().ok().flatten()).map(|id| id.0),
            ran: (self.opt_ie::<ie::RAN_UE_NGAP_ID>().ok().flatten()).map(|id| id.0),
        };
        if ids != UeIds::default() {
            return ids;
        }
        match self.opt_ie::<ie::UE_NGAP_IDs>() {
            Ok(Some(UENGAPIDs::uE_NGAP_ID_pair(pair))) => UeIds {
                amf: Some(pair.amf_ue_ngap_id.0),
                ran: Some(pair.ran_ue_ngap_id.0),
            },
            Ok(Some(UENGAPIDs::aMF_UE_NGAP_ID(id))) => UeIds {
                amf: Some(id.0),
                ran: None,
            },
            _ => ids,
        }
    }

    /// Returns whether this PDU uses UE-associated signalling (TS 38.413 §8).
    ///
    /// The procedure decides. An ERROR INDICATION is UE-associated if it names a UE. An
    /// unknown procedure and a private message are not UE-associated.
    pub fn is_ue_associated(&self) -> bool {
        let set = Ngap::object_set(self.direction(), self.procedure_code());
        let ies = set.and_then(|set| set.ies).unwrap_or_default();
        // Each message of UE-associated signalling has a mandatory identifier of the UE. That of
        // an ERROR INDICATION is optional, and the other messages have none.
        ies.iter().any(|(id, _, presence)| {
            UE_IDS.contains(id)
                && (*presence == Presence::Mandatory || self.ue_ids() != UeIds::default())
        })
    }

    /// Returns the SCTP stream to send this PDU on (TS 38.412 §7).
    ///
    /// Stream 0 carries the signalling that is not UE-associated. A UE has one of the other
    /// streams. Pass the node that sends the PDU, because a node picks the stream by the
    /// identifier that it assigned itself. All PDUs with this identifier go on the same stream.
    ///
    /// A PDU without the identifier of its sender takes the stream of the other identifier,
    /// which can differ from the stream of the UE. Put both identifiers in an ERROR INDICATION
    /// for a UE, as TS 38.413 §8.7.5.2 requires.
    ///
    /// `outbound_streams` is the number of streams that the association has in the direction
    /// of the peer.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorKind::Argument`] if this PDU is UE-associated and `outbound_streams` is
    /// less than 2. Such an association cannot carry the signalling of a UE.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxirush_ngap::{Sender, build_ngap, ngap::*};
    ///
    /// // The AMF does not have an identifier for this UE yet
    /// let first = build_ngap!(InitialUEMessage, RAN_UE_NGAP_ID(7), NAS_PDU(vec![0]))?;
    /// let later = build_ngap!(UplinkNASTransport,
    ///     AMF_UE_NGAP_ID(42),
    ///     RAN_UE_NGAP_ID(7),
    ///     NAS_PDU(vec![0]),
    /// )?;
    /// assert_eq!(first.stream(Sender::Ran, 10)?, 8);
    /// assert_eq!(later.stream(Sender::Ran, 10)?, 8);
    ///
    /// let setup = build_ngap!(NGSetupRequest,)?;
    /// assert_eq!(setup.stream(Sender::Ran, 10)?, 0);
    /// # Ok::<(), oxirush_ngap::Error>(())
    /// ```
    pub fn stream(&self, sender: Sender, outbound_streams: u16) -> Result<u16, Error> {
        if !self.is_ue_associated() {
            return Ok(0);
        }
        if outbound_streams < 2 {
            return Err(Error::new(
                ErrorKind::Argument,
                format!(
                    "invalid number of streams: expected 2 or more for the signalling of a UE, \
                     found {outbound_streams}"
                ),
            ));
        }
        let ids = self.ue_ids();
        let (amf, ran) = (ids.amf, ids.ran.map(u64::from));
        // A HANDOVER FAILURE names only the identifier of the other node.
        let id = match sender {
            Sender::Amf => amf.or(ran),
            Sender::Ran => ran.or(amf),
        };
        let others = u64::from(outbound_streams - 1);
        Ok(1 + (id.unwrap_or(0) % others) as u16)
    }
}
