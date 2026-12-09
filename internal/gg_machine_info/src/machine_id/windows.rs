use std::ptr;

use uuid::Uuid;
use windows_sys::Win32::System::SystemInformation::{GetSystemFirmwareTable, RSMB};

use super::MachineId;

const TABLE_HEADER_LENGTH: usize = 8;
const SYSTEM_INFORMATION: u8 = 1;
const END_OF_TABLE: u8 = 127;
const UUID_OFFSET: usize = 8;
const UUID_LENGTH: usize = 16;
const PLACEHOLDERS: [u128; 6] = [
    0,
    u128::MAX,
    0x0300_0200_0400_0500_0006_0007_0008_0009,
    0x0302_0100_0504_0706_0809_0a0b_0c0d_0e0f,
    0x1000_0000_0000_8000_0040_0000_0000_0000,
    0xfefe_fefe_fefe_fefe_fefe_fefe_fefe_fefe,
];

impl MachineId {
    pub(super) fn from_operating_system() -> Option<Self> {
        // SAFETY: A null buffer of size 0 is accepted and yields the size of
        // the table.
        let size = unsafe { GetSystemFirmwareTable(RSMB, 0, ptr::null_mut(), 0) };
        let mut table = vec![0u8; usize::try_from(size).ok()?];
        // SAFETY: `size` is the length of the buffer.
        let written = unsafe { GetSystemFirmwareTable(RSMB, 0, table.as_mut_ptr(), size) };
        if written == 0 || written > size {
            return None;
        }
        Self::from_firmware_table(table.get(..usize::try_from(written).ok()?)?)
    }

    /// Returns the UUID of the system in the raw SMBIOS data `table`, or `None`
    /// if there is none or it is a placeholder.
    fn from_firmware_table(table: &[u8]) -> Option<Self> {
        let mut structures = table.get(TABLE_HEADER_LENGTH..)?;
        loop {
            let kind = *structures.first()?;
            let length = usize::from(*structures.get(1)?);
            if kind == END_OF_TABLE {
                return None;
            }
            if kind == SYSTEM_INFORMATION {
                let formatted = structures.get(..length)?;
                let bytes = formatted.get(UUID_OFFSET..UUID_OFFSET + UUID_LENGTH)?;
                let uuid = Uuid::from_bytes_le(bytes.try_into().ok()?);
                if PLACEHOLDERS.contains(&uuid.as_u128()) {
                    return None;
                }
                return Some(Self(uuid.to_string()));
            }
            let strings = structures.get(length..)?;
            let end = strings.windows(2).position(|pair| pair == [0, 0])?;
            structures = strings.get(end + 2..)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::process::Command;

    use yare::parameterized;

    use super::*;

    const TABLE_HEADER: &[u8] = &[0, 3, 5, 0, 0, 0, 0, 0];
    const BIOS_INFORMATION: &[u8] = b"\x00\x05\x00\x00\x01vendor\0version\0\0";
    const SYSTEM_INFORMATION_HEADER: &[u8] = &[1, 27, 1, 0, 1, 2, 3, 4];
    const SYSTEM_INFORMATION_TAIL: &[u8] = b"\x06\x05\x06maker\0product\0\0";
    const END: &[u8] = &[127, 4, 2, 0, 0, 0];
    const UUID: [u8; 16] = [
        0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff,
    ];

    fn table(uuid: [u8; 16]) -> Vec<u8> {
        [
            TABLE_HEADER,
            BIOS_INFORMATION,
            SYSTEM_INFORMATION_HEADER,
            &uuid,
            SYSTEM_INFORMATION_TAIL,
            END,
        ]
        .concat()
    }

    /// GIVEN raw SMBIOS data with a system UUID
    /// WHEN the identifier is read from it
    /// THEN the first three fields are read as little endian
    #[test]
    fn identifier_is_the_system_uuid() {
        let id = MachineId::from_firmware_table(&table(UUID));

        assert_eq!(id, Some(MachineId::from("33221100-5544-7766-8899-aabbccddeeff")));
    }

    /// GIVEN raw SMBIOS data whose system UUID is a placeholder
    /// WHEN the identifier is read from it
    /// THEN there is none
    #[parameterized(
        all_zeros = { "00000000-0000-0000-0000-000000000000" },
        all_fs_upper = { "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF" },
        ami_default = { "03000200-0400-0500-0006-000700080009" },
        scrambled = { "03020100-0504-0706-0809-0a0b0c0d0e0f" },
        one_zeros = { "10000000-0000-8000-0040-000000000000" },
        fefe_windows = { "FEFEFEFE-FEFE-FEFE-FEFE-FEFEFEFEFEFE" },
    )]
    fn placeholder_gives_no_identifier(placeholder: &str) {
        let uuid = Uuid::parse_str(placeholder).unwrap().to_bytes_le();

        assert_eq!(MachineId::from_firmware_table(&table(uuid)), None);
    }

    /// GIVEN raw SMBIOS data without system information
    /// WHEN the identifier is read from it
    /// THEN there is none
    #[test]
    fn table_without_system_information_has_no_identifier() {
        let table = [TABLE_HEADER, BIOS_INFORMATION, END].concat();

        assert_eq!(MachineId::from_firmware_table(&table), None);
    }

    /// GIVEN raw SMBIOS data that ends inside the system UUID
    /// WHEN the identifier is read from it
    /// THEN there is none
    #[test]
    fn truncated_table_has_no_identifier() {
        let table =
            [TABLE_HEADER, BIOS_INFORMATION, SYSTEM_INFORMATION_HEADER, &UUID[..8]].concat();

        assert_eq!(MachineId::from_firmware_table(&table), None);
    }

    /// GIVEN a machine whose firmware reports a UUID through WMI
    /// WHEN the identifier of the machine is read
    /// THEN it is that UUID normalized as ggshield does, or none for a placeholder
    #[test]
    fn identifier_is_the_uuid_that_wmi_reports() {
        let system_root = env::var("SystemRoot").unwrap();
        let output =
            Command::new(format!(r"{system_root}\System32\WindowsPowerShell\v1.0\powershell.exe"))
                .args([
                    "-NoProfile",
                    "-Command",
                    "(Get-CimInstance Win32_ComputerSystemProduct).UUID",
                ])
                .output()
                .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let stdout = String::from_utf8(output.stdout).unwrap();
        let stripped = stdout.trim().replace("urn:", "").replace("uuid:", "");
        let hex = stripped.trim_matches(['{', '}']).replace('-', "");
        let Some(uuid) = Uuid::try_parse(&hex).ok().filter(|_| hex.len() == 32) else {
            return;
        };
        if PLACEHOLDERS.contains(&uuid.as_u128()) {
            assert_eq!(MachineId::from_operating_system(), None);
            return;
        }
        let expected = MachineId::from(uuid.to_string());

        assert_eq!(MachineId::from_operating_system(), Some(expected.clone()));
        assert_eq!(MachineId::current(), expected);
    }
}
