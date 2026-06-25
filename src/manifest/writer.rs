use crate::manifest::{ManifestFile, Project};
use anyhow::Result;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, Event};
use quick_xml::writer::Writer;
use std::io::Cursor;

pub fn render_manifest(manifest: &ManifestFile) -> Result<String> {
    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    writer.write_event(Event::Start(BytesStart::new("manifest")))?;

    for remote in &manifest.remotes {
        let mut elem = BytesStart::new("remote");
        elem.push_attribute(("name", remote.name.as_str()));
        push_opt(&mut elem, "fetch", remote.fetch.as_deref());
        push_opt(&mut elem, "review", remote.review.as_deref());
        writer.write_event(Event::Empty(elem))?;
    }

    if let Some(default) = &manifest.default {
        let mut elem = BytesStart::new("default");
        push_opt(&mut elem, "remote", default.remote.as_deref());
        push_opt(&mut elem, "revision", default.revision.as_deref());
        writer.write_event(Event::Empty(elem))?;
    }

    for include in &manifest.includes {
        let mut elem = BytesStart::new("include");
        elem.push_attribute(("name", include.name.as_str()));
        writer.write_event(Event::Empty(elem))?;
    }

    for project in &manifest.projects {
        write_project(&mut writer, project)?;
    }

    writer.write_event(Event::End(BytesEnd::new("manifest")))?;
    Ok(String::from_utf8(writer.into_inner().into_inner())? + "\n")
}

fn write_project(writer: &mut Writer<Cursor<Vec<u8>>>, project: &Project) -> Result<()> {
    let mut elem = BytesStart::new("project");
    elem.push_attribute(("name", project.name.as_str()));
    push_opt(&mut elem, "path", project.path.as_deref());
    push_opt(&mut elem, "remote", project.remote.as_deref());
    push_opt(&mut elem, "revision", project.revision.as_deref());
    push_opt(&mut elem, "groups", project.groups.as_deref());
    let depth = project.clone_depth.map(|depth| depth.to_string());
    push_opt(&mut elem, "clone-depth", depth.as_deref());
    writer.write_event(Event::Empty(elem))?;
    Ok(())
}

fn push_opt(elem: &mut BytesStart<'_>, key: &'static str, value: Option<&str>) {
    if let Some(value) = value {
        elem.push_attribute((key, value));
    }
}
