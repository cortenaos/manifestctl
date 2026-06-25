use crate::manifest::{DefaultRemote, Include, ManifestFile, Project, Remote};
use anyhow::{Context, Result, bail};
use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;

pub fn parse_manifest(xml: &str) -> Result<ManifestFile> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut manifest = ManifestFile::default();

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(event) | Event::Empty(event) => match event.name().as_ref() {
                b"remote" => manifest.remotes.push(Remote {
                    name: attr(&event, b"name")?,
                    fetch: attr_opt(&event, b"fetch")?,
                    review: attr_opt(&event, b"review")?,
                }),
                b"default" => {
                    manifest.default = Some(DefaultRemote {
                        remote: attr_opt(&event, b"remote")?,
                        revision: attr_opt(&event, b"revision")?,
                    });
                }
                b"include" => manifest.includes.push(Include {
                    name: attr(&event, b"name")?,
                }),
                b"project" => manifest.projects.push(Project {
                    name: attr(&event, b"name")?,
                    path: attr_opt(&event, b"path")?,
                    remote: attr_opt(&event, b"remote")?,
                    revision: attr_opt(&event, b"revision")?,
                    groups: attr_opt(&event, b"groups")?,
                    clone_depth: parse_clone_depth(attr_opt(&event, b"clone-depth")?)?,
                }),
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    Ok(manifest)
}

fn attr(event: &BytesStart<'_>, key: &[u8]) -> Result<String> {
    attr_opt(event, key)?.with_context(|| {
        format!(
            "missing required attribute {}",
            String::from_utf8_lossy(key)
        )
    })
}

fn attr_opt(event: &BytesStart<'_>, key: &[u8]) -> Result<Option<String>> {
    for attr in event.attributes() {
        let attr = attr?;
        if attr.key.as_ref() == key {
            return Ok(Some(String::from_utf8(attr.value.into_owned())?));
        }
    }
    Ok(None)
}

fn parse_clone_depth(value: Option<String>) -> Result<Option<u32>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let depth: u32 = value.parse().context("clone-depth must be an integer")?;
    if depth == 0 {
        bail!("clone-depth must be greater than zero");
    }
    Ok(Some(depth))
}
