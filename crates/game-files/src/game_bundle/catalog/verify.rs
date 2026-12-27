use super::{screen_path, Error, GameBundle, LayoutArchive, Verified, LANGUAGES};
use crate::{assets::Id, brres, bti, demo, environment, rel, rel_names, staffroll};

fn extra_member(path: &str, data: &[u8]) -> Result<(), Error> {
    match path.rsplit('.').next() {
        Some("brres") => {
            brres::read(data)?;
        }
        Some("bti") => {
            bti::Bti::parse(data)?;
        }
        Some("bfog" | "blight" | "blmap" | "bdof") => {
            environment::parse(data)?;
        }
        Some("bin") if path.starts_with("moviedata/") || path.starts_with("moviesound/") => {
            demo::parse(data)?;
        }
        _ => return Err(Error(format!("unsupported asset {path}"))),
    }
    Ok(())
}

impl GameBundle {
    // All other typed IDs already go through their native readers in integrity().
    fn verify_extra(&self, path: &str) -> Result<(), Error> {
        if path == "opening.bnr"
            || path == "US/save_banner/save_banner.arc"
            || LANGUAGES.iter().any(|&l| {
                path == screen_path(l) || path == format!("US/{}/Message/Message.arc", l.folder())
            })
            || path.starts_with("Replay/")
            || path.ends_with(".brfnt")
            || matches!(
                path.strip_prefix("HomeButton2/"),
                Some(
                    "home.csv"
                        | "home_nosave.csv"
                        | "config.txt"
                        | "HomeBtnIcon.brtex"
                        | "homeBtnIcon.tpl"
                        | "SpeakerSe.arc"
                        | "HomeButtonSe.arc"
                )
            )
        {
            return Ok(());
        }
        let data = self.read_path(path)?;
        if path.ends_with(".arc") && (path.starts_with("Env/") || path.starts_with("MovieDemo/")) {
            for (name, b) in crate::archive_files(data)? {
                extra_member(name.trim_start_matches("./"), &b)
                    .map_err(|e| Error(format!("{name}: {e}")))?;
            }
        } else if path.ends_with(".rel.LZ") {
            let raw = gx::nintendo_lz::decode(&data, crate::EXPANSION_LIMIT)
                .map_err(|e| Error(format!("REL compression: {e:?}")))?;
            rel::Rel::parse(&raw)?;
        } else if path == "WIIMJ2DNP.str" {
            rel_names::parse(&data)?;
        } else if path.ends_with("/staffroll.bin") {
            staffroll::parse(&data)?;
        } else if path.starts_with("COPYDATE_") || path.starts_with("REV_INFO_") {
            crate::build_marker::parse(path, &data)?;
        } else {
            return Err(Error(format!("unhandled disc file {path}")));
        }
        Ok(())
    }

    /// Check the US retail front-end, input timelines and remaining loose
    /// resources as well as the native package cross-references. This checks
    /// structure and links, not authenticity or revision-specific hashes.
    pub fn verify_integrity(&self) -> Result<Verified, Error> {
        let base = self.integrity()?;
        let fonts = self.fonts()?;
        for lang in LANGUAGES {
            for name in [
                "mj2d00_MessageFont_32_I4.brfnt",
                "mj2d00_numberFont_I4A.brfnt",
                "mj2d00_PictureFont_32_RGBA8.brfnt",
                "mj2d01_marioFont_64_IA4.brfnt",
            ] {
                self.font(lang, name)?;
            }
        }
        let menu = self.home_menu()?;
        self.save_banner()?;
        let opening = self.opening_banner()?;
        for members in [&opening.icon, &opening.banner] {
            let mut layout = LayoutArchive::default();
            for (path, data) in members {
                layout.insert(path, data)?;
            }
        }
        for asset in self.assets.iter() {
            if let Id::File(path) = asset.id {
                self.verify_extra(path)
                    .map_err(|e| Error(format!("{path}: {e}")))?;
            }
        }
        let mut report = Verified {
            base,
            fonts: fonts.len(),
            sheets: fonts.values().map(|a| a.sheets.len()).sum(),
            mapped_codes: fonts.values().map(|a| a.glyphs.len()).sum(),
            home_screens: menu.screens.len(),
            home_sequences: menu.sequences,
            speaker_clips: menu.speaker_samples.len(),
            opening_members: opening.icon.len() + opening.banner.len(),
            save_textures: 2,
            replay_frames: 0,
            input_samples: 0,
            input_transitions: 0,
        };
        for &id in self.recordings()?.keys() {
            let timeline = self.timeline(id)?;
            report.replay_frames += timeline.frames();
            report.input_samples += timeline.frames() * timeline.players();
            report.input_transitions += timeline.transitions().count();
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_members_and_truncated_movies_fail() {
        for name in [
            "other.dat",
            "moviedata/test.bin",
            "moviesound/test.bin",
            "env.bfog",
            "font.bti",
            "model.brres",
        ] {
            assert!(extra_member(name, &[]).is_err());
        }
    }

    #[test]
    fn only_empty_revision_markers_are_accepted() {
        for len in [0, 1] {
            let paths = ["opening.bnr", "REV_INFO_test", "unexpected"]
                .map(str::to_owned)
                .to_vec();
            let b = GameBundle::from_source((paths, move |_: &str| Ok(vec![0; len]))).unwrap();
            assert_eq!(b.verify_extra("REV_INFO_test").is_ok(), len == 0);
            assert!(b.verify_extra("unexpected").is_err());
        }
    }
}
