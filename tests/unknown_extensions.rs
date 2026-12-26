use oxirush_ngap::aper::{AsnType, Decode, Error, Reader, decode, encode};
use oxirush_ngap::ngap::{SD, SNSSAI, SST, SliceSupportList, ULCPSecurityInformation};

/// The first SliceSupportItem has a future SEQUENCE extension addition.
/// Its open type must be skipped before decoding the following item
/// (X.691 (02/2021) §19.8-19.9).
#[test]
fn unknown_sequence_addition_preserves_the_following_item() {
    let wire = hex::decode("000180080801000010").unwrap();
    let value = decode::<SliceSupportList>(&wire).unwrap();
    assert_eq!(
        value
            .0
            .iter()
            .map(|item| item.s_nssai.sst.0[0])
            .collect::<Vec<_>>(),
        [1, 2],
    );
    // Unknown additions are skipped, so encoding retains the understood root.
    assert_eq!(
        encode(&value).unwrap(),
        hex::decode("000100080080").unwrap()
    );
}

/// An S-NSSAI, then a number of one octet: what follows the additions of a value is
/// read where they end.
#[derive(Debug, PartialEq)]
struct FollowingSNSSAI {
    value: SNSSAI,
    following: u8,
}

impl AsnType for FollowingSNSSAI {
    const NAME: &'static str = "FollowingSNSSAI";
}

impl<'a> Decode<'a> for FollowingSNSSAI {
    fn decode(reader: &mut Reader<'a>) -> Result<Self, Error> {
        Ok(Self {
            value: SNSSAI::decode(reader)?,
            following: reader.unsigned(0, 255, false)? as u8,
        })
    }
}

/// Hand-built X.691 fields, independent of the writer of the crate. In particular,
/// normally small lengths <=64 encode n-1 in six unaligned bits; larger
/// bitmaps use an unconstrained length (X.691 (02/2021) §11.9.3.4),
/// including fragments.
#[derive(Default)]
struct Wire(Vec<bool>);

impl Wire {
    fn bits(&mut self, value: usize, count: usize) {
        for bit in (0..count).rev() {
            self.0.push(value & (1 << bit) != 0);
        }
    }

    fn align(&mut self) {
        while !self.0.len().is_multiple_of(8) {
            self.0.push(false);
        }
    }

    fn byte(&mut self, value: u8) {
        self.align();
        self.bits(value.into(), 8);
    }

    fn length(&mut self, value: usize) {
        if value < 128 {
            self.byte(value as u8);
        } else {
            self.byte(0x80 | (value >> 8) as u8);
            self.byte(value as u8);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        self.align();
        let octet = |bits: &[bool]| {
            bits.iter()
                .fold(0, |octet, bit| octet << 1 | u8::from(*bit))
        };
        self.0.chunks(8).map(octet).collect()
    }
}

fn extended_snssai(count: usize, fragmented_open_type: bool) -> Vec<u8> {
    let mut wire = Wire::default();
    wire.bits(1, 1); // SNSSAI has extension additions.
    wire.bits(0, 2); // SD and iE-Extensions are absent.
    wire.bits(1, 8); // SST is a fixed one-octet string, unaligned.
    if count <= 64 {
        wire.bits(0, 1);
        wire.bits(count - 1, 6);
        for bit in 0..count {
            wire.bits(usize::from(bit == 0 || bit == count - 1), 1);
        }
    } else {
        wire.bits(1, 1);
        let mut offset = 0;
        while count - offset >= 16384 {
            let blocks = ((count - offset) / 16384).min(4);
            wire.byte(0xc0 | blocks as u8);
            for bit in offset..offset + blocks * 16384 {
                wire.bits(usize::from(bit == 0 || bit == count - 1), 1);
            }
            offset += blocks * 16384;
        }
        wire.length(count - offset);
        for bit in offset..count {
            wire.bits(usize::from(bit == 0 || bit == count - 1), 1);
        }
    }
    for _ in 0..if count == 1 { 1 } else { 2 } {
        if fragmented_open_type {
            wire.byte(0xc1);
            for _ in 0..16384 {
                wire.byte(0x5a);
            }
            wire.byte(0); // Exact-size fragments need a final zero length.
        } else {
            wire.byte(1);
            wire.byte(0x5a);
        }
    }
    wire.byte(0x7c); // The following field must remain intact.
    wire.finish()
}

#[test]
fn unknown_additions_handle_small_large_and_fragmented_bitmaps() {
    let expected = FollowingSNSSAI {
        value: SNSSAI {
            sst: SST([1]),
            sd: None,
            ie_extensions: None,
        },
        following: 0x7c,
    };
    for count in [1, 64, 65, 128, 16384, 65536] {
        let wire = extended_snssai(count, false);
        assert_eq!(decode::<FollowingSNSSAI>(&wire).unwrap(), expected);
        assert!(decode::<FollowingSNSSAI>(&wire[..wire.len() - 1]).is_err());
    }
}

#[test]
fn unknown_fragmented_open_types_preserve_following_fields_and_reject_truncation() {
    for count in [1, 64, 65, 128] {
        let wire = extended_snssai(count, true);
        assert_eq!(decode::<FollowingSNSSAI>(&wire).unwrap().following, 0x7c);
        for cut in 0..wire.len() {
            assert!(
                decode::<FollowingSNSSAI>(&wire[..cut]).is_err(),
                "accepted truncated addition: bitmap={count}, prefix={cut}",
            );
        }
    }
}

#[test]
fn unknown_additions_reject_truncated_small_open_types() {
    for count in [1, 64, 65, 128] {
        let wire = extended_snssai(count, false);
        for cut in 0..wire.len() {
            assert!(decode::<FollowingSNSSAI>(&wire[..cut]).is_err());
        }
    }
}

#[test]
fn root_fields_keep_the_original_sequence_layout() {
    // The extension bit, a bit for each of the two members that may be absent, the SST
    // in eight bits, then the SD, which is three octets and so starts an octet.
    let value = SNSSAI {
        sst: SST([1]),
        sd: Some(SD([1, 2, 3])),
        ie_extensions: None,
    };
    let wire = encode(&value).unwrap();
    assert_eq!(wire, [0b0100_0000, 0b0010_0000, 1, 2, 3]);
    assert_eq!(decode::<SNSSAI>(&wire).unwrap(), value);
}

/// What X.691 (02/2021) gives another form is read, and noted as a fault. The extension
/// bit of a SEQUENCE is one when an addition is present, and zero otherwise (§19.1), the
/// length of a bitmap of 64 additions or fewer is in six bits (§11.9.3.4), and a complete
/// encoding is one octet at least (§11.1.4). Each of those forms says its value.
///
/// A differential run against the codec of rasn found the first of these, which the
/// crate read as a value without additions and did not note.
#[test]
fn an_extension_in_another_form_than_its_clause_is_read_and_noted() {
    use oxirush_ngap::aper::{Fault, decode_with_faults};
    let noted = |octets: &[u8]| {
        let (value, faults) = decode_with_faults::<ULCPSecurityInformation>(octets).unwrap();
        assert_eq!(encode(&value).unwrap(), [0x00, 0x02, 0x00], "{octets:02x?}");
        faults.iter().map(|noted| noted.fault).collect::<Vec<_>>()
    };
    // The extension bit, no iE-Extensions, the 16 bits of the MAC and the 5 of the
    // count, then the bitmap of the additions: a one bit for the form of more than 64
    // bits, and its length, which is zero.
    assert_eq!(noted(&[0x80, 0x02, 0x01, 0x00]), [Fault::NoAddition]);
    // A bitmap of one addition, which is not present.
    assert_eq!(noted(&[0x80, 0x02, 0x00, 0x00]), [Fault::NoAddition]);
    // One addition that is present, counted in the form of more than 64 bits.
    assert_eq!(
        noted(&[0x80, 0x02, 0x01, 0x01, 0x80, 0x01, 0xaa]),
        [Fault::SmallLengthAsLarge]
    );
    // One addition that is present, in an open type of no octet.
    assert_eq!(
        noted(&[0x80, 0x02, 0x00, 0x02, 0x00]),
        [Fault::EmptyOpenType]
    );
    // The same addition in one octet is skipped, and the value is read.
    let value = decode::<ULCPSecurityInformation>(&[0x80, 0x02, 0x00, 0x02, 0x01, 0x00]).unwrap();
    assert_eq!(encode(&value).unwrap(), [0x00, 0x02, 0x00]);
}

/// A later value of an extensible type is legal PER. A missing root index is not.
#[test]
fn time_to_wait_distinguishes_a_later_value_from_a_transfer_syntax_error() {
    use oxirush_ngap::{Deviation, aper::check::answer, build_ngap, ngap::*};

    let mut pdu = build_ngap!(
        NGSetupFailure,
        Cause(Cause::misc(CauseMisc::unspecified)),
        TimeToWait(TimeToWait::v60s),
    )
    .unwrap();
    let mut ies = pdu.protocol_ies().unwrap().into_owned();
    assert_eq!(&*ies.0[1].value, [0x50]);
    assert!(pdu.check().unwrap().is_empty());
    ies.0[1].value = vec![0x60].into();
    pdu.set_protocol_ies(ies.clone()).unwrap();
    let deviations = pdu.check().unwrap();
    assert!(matches!(
        deviations.as_slice(),
        [Deviation::UndecodableIe { id: 107, .. }]
    ));
    assert_eq!(
        answer(&deviations),
        Some((CauseProtocol::transfer_syntax_error, true))
    );
    ies.0[1].value = vec![0x80].into();
    pdu.set_protocol_ies(ies).unwrap();
    let deviations = pdu.check().unwrap();
    assert!(matches!(
        deviations.as_slice(),
        [Deviation::OutsideRoot { id: 107, .. }]
    ));
    assert_eq!(answer(&deviations), None);
}

/// TS 38.413, 10.3: a receiver does not comprehend a value that a later version adds after
/// the extension marker, and acts on it by the criticality of the IE. The Cause of a UE
/// CONTEXT RELEASE REQUEST has the criticality `ignore`.
#[test]
fn a_later_cause_follows_the_criticality_of_its_ie() {
    use oxirush_ngap::{Deviation, build_ngap, ie, ngap::*};
    let mut pdu = build_ngap!(
        UEContextReleaseRequest,
        AMF_UE_NGAP_ID(42u64),
        RAN_UE_NGAP_ID(7u32),
        Cause(Cause::misc(CauseMisc::unspecified)),
    )
    .unwrap();
    let mut ies = pdu.protocol_ies().unwrap().into_owned();
    // Three bits for the alternative radioNetwork, the extension bit of its values, and 20,
    // the first number that this version does not have
    ies.0[2].value = vec![0b0001_0010, 0b1000_0000].into();
    pdu.set_protocol_ies(ies).unwrap();

    let deviations = pdu.check().unwrap();
    let [deviation @ Deviation::OutsideRoot { .. }] = &deviations[..] else {
        panic!("{deviations:?}");
    };
    assert_eq!(
        deviation.to_string(),
        "Cause (IE 15), at position 2, has a value of a later version of its type: the type \
         has no index 20 after its extension marker",
    );
    assert_eq!((deviation.cause(), deviation.rejects()), (None, false));
    let error = pdu.ie::<ie::Cause>().unwrap().unwrap_err();
    assert!(error.is_of_later_version());
    assert_eq!(Deviation::of(&error).as_ref(), Some(deviation));
}
