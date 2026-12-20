//! No-Intro and Redump DAT files (Logiqx XML): the list of verified dumps,
//! with each file's size, CRC32, SHA-1 and, for discs, the serial.
//!
//! The user imports the DAT files they downloaded from No-Intro or Redump;
//! Patina does not fetch them.

use std::io::BufRead;

use quick_xml::events::Event;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dat {
    /// The header name, such as `Sony - PlayStation 2`.
    pub system: String,
    pub entries: Vec<DatEntry>,
}

/// One file of one verified game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatEntry {
    /// The verified name, such as `Final Fantasy X (USA)`.
    pub game: String,
    pub file_name: String,
    pub size: Option<u64>,
    /// Lowercase hex.
    pub crc32: Option<String>,
    /// Lowercase hex.
    pub sha1: Option<String>,
    pub serial: Option<String>,
}

#[derive(Debug, thiserror::Error)]
#[error("not a DAT file: {0}")]
pub struct DatError(String);

/// Games with more files than this are not ROM sets; stops runaway files.
const MAX_ENTRIES: usize = 2_000_000;

/// Running state while reading one DAT file.
#[derive(Default)]
struct Parser {
    path: Vec<String>,
    system: String,
    entries: Vec<DatEntry>,
    is_datafile: bool,
    game_name: Option<String>,
    game_serial: Option<String>,
    game_start: usize,
    text: String,
}

impl Parser {
    fn open(&mut self, name: &str, attributes: &[(String, String)]) -> Result<(), DatError> {
        match name {
            "datafile" => self.is_datafile = true,
            "game" | "machine" => {
                self.game_name = attribute(attributes, "name");
                self.game_serial = None;
                self.game_start = self.entries.len();
            }
            "rom" if self.game_name.is_some() => {
                if self.entries.len() >= MAX_ENTRIES {
                    return Err(DatError("too many entries".into()));
                }
                self.entries.push(DatEntry {
                    game: self.game_name.clone().unwrap_or_default(),
                    file_name: attribute(attributes, "name").unwrap_or_default(),
                    size: attribute(attributes, "size").and_then(|size| size.parse().ok()),
                    crc32: attribute(attributes, "crc").map(|value| value.to_ascii_lowercase()),
                    sha1: attribute(attributes, "sha1").map(|value| value.to_ascii_lowercase()),
                    serial: attribute(attributes, "serial"),
                });
            }
            _ => {}
        }
        self.text.clear();
        self.path.push(name.to_owned());
        Ok(())
    }

    fn close(&mut self) {
        let Some(name) = self.path.pop() else { return };
        let parent = self.path.last().map(String::as_str);
        match (name.as_str(), parent) {
            ("name", Some("header")) => self.system = self.text.trim().to_owned(),
            ("serial", Some("game" | "machine")) => {
                self.game_serial =
                    Some(self.text.trim().to_owned()).filter(|serial| !serial.is_empty());
            }
            ("game" | "machine", _) => {
                // Redump puts the serial on the game, after its files.
                if let Some(serial) = &self.game_serial {
                    for entry in &mut self.entries[self.game_start..] {
                        entry.serial.get_or_insert_with(|| serial.clone());
                    }
                }
                self.game_name = None;
            }
            _ => {}
        }
        self.text.clear();
    }
}

pub fn parse(reader: impl BufRead) -> Result<Dat, DatError> {
    let mut reader = quick_xml::Reader::from_reader(reader);
    let mut buffer = Vec::new();
    let mut parser = Parser::default();
    loop {
        let event = reader
            .read_event_into(&mut buffer)
            .map_err(|error| DatError(error.to_string()))?;
        match event {
            Event::Start(element) => {
                let name = element.local_name().as_ref().to_owned();
                parser.open(&name, &read_attributes(&element)?)?;
            }
            Event::Empty(element) => {
                let name = element.local_name().as_ref().to_owned();
                parser.open(&name, &read_attributes(&element)?)?;
                parser.close();
            }
            Event::End(_) => parser.close(),
            Event::Text(content) => parser.text.push_str(&content.xml10_content()),
            Event::GeneralRef(reference) => {
                let name: &str = &reference;
                parser.text.push_str(match name {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "",
                });
            }
            Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    if !parser.is_datafile {
        return Err(DatError("no datafile element".into()));
    }
    Ok(Dat {
        system: parser.system,
        entries: parser.entries,
    })
}

fn read_attributes(
    element: &quick_xml::events::BytesStart<'_>,
) -> Result<Vec<(String, String)>, DatError> {
    element
        .attributes()
        .map(|attribute| {
            let attribute = attribute.map_err(|error| DatError(error.to_string()))?;
            let key = attribute.key.local_name().as_ref().to_owned();
            let value = attribute
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map_err(|error| DatError(error.to_string()))?
                .into_owned();
            Ok((key, value))
        })
        .collect()
}

fn attribute(attributes: &[(String, String)], key: &str) -> Option<String> {
    attributes
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.clone())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_INTRO: &str = r#"<?xml version="1.0"?>
<!DOCTYPE datafile PUBLIC "-//Logiqx//DTD ROM Management Datafile//EN" "http://www.logiqx.com/dtds/datafile.dtd">
<datafile>
	<header>
		<name>Nintendo - Nintendo Entertainment System (Headerless)</name>
		<version>20261201</version>
	</header>
	<game name="Example Quest (USA)">
		<description>Example Quest (USA)</description>
		<rom name="Example Quest (USA).nes" size="262144" crc="1A2B3C4D" md5="00" sha1="0123456789ABCDEF0123456789ABCDEF01234567"/>
	</game>
	<game name="Tom &amp; Jerry (Europe)">
		<rom name="Tom &amp; Jerry (Europe).nes" size="131072" crc="deadbeef" sha1="89abcdef0123456789abcdef0123456789abcdef"/>
	</game>
</datafile>"#;

    const REDUMP: &str = r#"<?xml version="1.0"?>
<datafile>
	<header><name>Sony - PlayStation 2</name></header>
	<game name="Sample Racer (USA)">
		<category>Games</category>
		<rom name="Sample Racer (USA).iso" size="4700000000" crc="cafebabe" sha1="ffffffffffffffffffffffffffffffffffffffff"/>
		<serial>SLUS-20312</serial>
	</game>
</datafile>"#;

    #[test]
    fn reads_a_no_intro_dat() {
        let dat = parse(NO_INTRO.as_bytes()).unwrap();
        assert_eq!(
            dat.system,
            "Nintendo - Nintendo Entertainment System (Headerless)"
        );
        assert_eq!(dat.entries.len(), 2);
        assert_eq!(dat.entries[0].game, "Example Quest (USA)");
        assert_eq!(dat.entries[0].crc32.as_deref(), Some("1a2b3c4d"));
        assert_eq!(
            dat.entries[0].sha1.as_deref(),
            Some("0123456789abcdef0123456789abcdef01234567")
        );
        assert_eq!(dat.entries[0].size, Some(262_144));
        assert_eq!(dat.entries[1].game, "Tom & Jerry (Europe)");
    }

    #[test]
    fn reads_redump_serials_after_the_files() {
        let dat = parse(REDUMP.as_bytes()).unwrap();
        assert_eq!(dat.system, "Sony - PlayStation 2");
        assert_eq!(dat.entries[0].serial.as_deref(), Some("SLUS-20312"));
        assert_eq!(dat.entries[0].size, Some(4_700_000_000));
    }

    #[test]
    fn refuses_files_that_are_not_dats() {
        assert!(parse("<html><body>hi</body></html>".as_bytes()).is_err());
        assert!(parse("not xml at all <<<".as_bytes()).is_err());
    }
}
