//! Owned front-end resources. Fonts are keyed by full file path or by
//! archive path plus member path, so identical filenames never shadow a locale.
use super::{cached, Error, GameBundle, Integrity, Language, LayoutArchive, LANGUAGES};
use crate::{banner, brfnt, brres, bti::Bti, home, tpl};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;
mod verify;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glyph {
    pub index: u16,
    pub widths: brfnt::Widths,
    pub sheet: usize,
    pub x: u32,
    pub y: u32,
}

pub struct FontAtlas {
    pub line_feed: i8,
    pub ascent: u8,
    pub height: u8,
    pub width: u8,
    pub baseline: i8,
    pub encoding: u8,
    pub cell_width: u8,
    pub cell_height: u8,
    pub sheet_width: u16,
    pub sheet_height: u16,
    pub sheet_format: u16,
    pub sheets: Vec<Vec<u8>>,
    pub glyphs: BTreeMap<u16, Glyph>,
    pub fallback: Glyph,
}

impl FontAtlas {
    pub fn parse(data: &[u8]) -> Result<Self, Error> {
        let f = brfnt::Font::parse(data)?;
        let size = match f.sheet_format {
            0..=6 | 14
                if (1..=1024).contains(&f.sheet_width) && (1..=1024).contains(&f.sheet_height) =>
            {
                gx::texture::level_size(
                    f.sheet_format.into(),
                    f.sheet_width.into(),
                    f.sheet_height.into(),
                )
            }
            _ => return Err(Error("unsupported font texture".into())),
        };
        if f.cell_width == 0
            || f.cell_height == 0
            || f.sheets.iter().any(|s| s.len() < size)
            || u32::from(f.cells_per_row) * (u32::from(f.cell_width) + 1) > u32::from(f.sheet_width)
            || u32::from(f.rows_per_sheet) * (u32::from(f.cell_height) + 1)
                > u32::from(f.sheet_height)
        {
            return Err(Error("invalid glyph grid or short font sheet".into()));
        }
        let glyph = |index| {
            let (sheet, x, y) = f
                .cell(index)
                .ok_or_else(|| Error(format!("glyph {index} outside font sheets")))?;
            Ok::<_, Error>(Glyph {
                index,
                widths: f.widths(index),
                sheet,
                x,
                y,
            })
        };
        let fallback = glyph(f.alternate_glyph)?;
        let mut glyphs = BTreeMap::new();
        for (&code, &index) in &f.map {
            glyphs.insert(code, glyph(index)?);
        }
        Ok(Self {
            line_feed: f.line_feed,
            ascent: f.ascent,
            height: f.height,
            width: f.width,
            baseline: f.baseline,
            encoding: f.encoding,
            cell_width: f.cell_width,
            cell_height: f.cell_height,
            sheet_width: f.sheet_width,
            sheet_height: f.sheet_height,
            sheet_format: f.sheet_format,
            sheets: f.sheets.into_iter().map(<[u8]>::to_vec).collect(),
            glyphs,
            fallback,
        })
    }

    pub fn glyph(&self, code: u16) -> Glyph {
        self.glyphs.get(&code).copied().unwrap_or(self.fallback)
    }
}

pub type FontCatalog = BTreeMap<String, FontAtlas>;

pub struct HomeMenu {
    pub config: home::Config,
    pub dialogs: Vec<Vec<String>>,
    pub no_save_dialogs: Vec<Vec<String>>,
    pub icons: Vec<tpl::Image>,
    pub icon_resources: usize,
    pub speaker_samples: BTreeMap<String, usize>,
    pub sequences: usize,
    pub bank_samples: usize,
    pub screens: BTreeMap<String, LayoutArchive>,
}

pub struct SaveBanner {
    pub banner: Bti,
    pub icon: Bti,
}

impl SaveBanner {
    fn from_members(members: Vec<(String, Vec<u8>)>) -> Result<Self, Error> {
        let mut banner = None;
        let mut icon = None;
        for (name, data) in members {
            let slot = match name.trim_start_matches("./") {
                "save_banner_US.bti" => &mut banner,
                "save_icon.bti" => &mut icon,
                _ => return Err(Error(format!("unknown save banner member {name}"))),
            };
            let texture = Bti::parse(&data)?;
            if texture.width == 0 || texture.height == 0 || slot.replace(texture).is_some() {
                return Err(Error(format!("empty or duplicate {name}")));
            }
        }
        Ok(Self {
            banner: banner.ok_or_else(|| Error("missing save banner".into()))?,
            icon: icon.ok_or_else(|| Error("missing save icon".into()))?,
        })
    }
}

fn screen_path(language: Language) -> &'static str {
    match language {
        Language::English => "US/HomeButton2/homeBtn_ENG.arc",
        Language::French => "US/HomeButton2/homeBtn_FRA.arc",
        Language::Spanish => "US/HomeButton2/homeBtn_SPA.arc",
    }
}

fn insert_font(fonts: &mut FontCatalog, path: &str, data: &[u8]) -> Result<(), Error> {
    let atlas = FontAtlas::parse(data).map_err(|e| Error(format!("{path}: {e}")))?;
    if fonts.insert(path.to_owned(), atlas).is_some() {
        return Err(Error(format!("duplicate font {path}")));
    }
    Ok(())
}

fn dialogs(data: &[u8]) -> Result<Vec<Vec<String>>, Error> {
    let rows = home::messages(data)?;
    if rows.len() != 4 || rows.iter().any(|r| r.len() != 10) {
        return Err(Error("invalid HOME dialog table".into()));
    }
    Ok(rows)
}

fn sounds(members: Vec<(String, Vec<u8>)>) -> Result<(usize, usize), Error> {
    let (mut bank, mut pcm, mut sequences) = (None, None, 0);
    for (name, data) in members {
        match name.rsplit('.').next() {
            Some("wt") if bank.is_none() => bank = Some(home::Bank::parse(&data)?),
            Some("pcm") if pcm.is_none() => pcm = Some(data),
            Some("mid") => {
                home::Sequence::parse(&data)?;
                sequences += 1;
            }
            _ => return Err(Error(format!("unexpected HOME sound {name}"))),
        }
    }
    let bank = bank.ok_or_else(|| Error("missing HOME bank".into()))?;
    let pcm = pcm.ok_or_else(|| Error("missing HOME samples".into()))?;
    if sequences == 0
        || bank.samples.is_empty()
        || bank.samples.iter().any(|s| s.data(&pcm).is_none())
    {
        return Err(Error("invalid HOME sound bank".into()));
    }
    Ok((sequences, bank.samples.len()))
}

impl GameBundle {
    pub fn fonts(&self) -> Result<&FontCatalog, Error> {
        cached(&self.fonts, || {
            let mut fonts = FontCatalog::new();
            for a in self.assets.iter() {
                if a.path.ends_with(".brfnt") {
                    insert_font(&mut fonts, a.path, &self.read(a.id)?)?;
                } else if a.path.starts_with("US/HomeButton2/") && a.path.ends_with(".arc") {
                    for (name, data) in crate::archive_files(self.read(a.id)?)? {
                        if name.ends_with(".brfnt") {
                            let key = format!("{}/{}", a.path, name.trim_start_matches("./"));
                            insert_font(&mut fonts, &key, &data)?;
                        }
                    }
                }
            }
            Ok(fonts)
        })
    }

    /// Exact BRFNT filename, including its extension.
    pub fn font(&self, language: Language, name: &str) -> Result<&FontAtlas, Error> {
        let path = format!("US/{}/Font/{name}", language.folder());
        self.fonts()?
            .get(&path)
            .ok_or_else(|| Error(format!("missing font {path}")))
    }

    pub fn opening_banner(&self) -> Result<&banner::Banner, Error> {
        cached(&self.opening, || {
            banner::parse(&self.read_path("opening.bnr")?)
        })
    }

    pub fn save_banner(&self) -> Result<&SaveBanner, Error> {
        cached(&self.save_banner, || {
            SaveBanner::from_members(crate::archive_files(
                self.read_path("US/save_banner/save_banner.arc")?,
            )?)
        })
    }

    pub fn home_menu(&self) -> Result<&HomeMenu, Error> {
        cached(&self.home, || {
            let read = |name: &str| self.read_path(&format!("HomeButton2/{name}"));
            let config = home::Config::parse(&read("config.txt")?)?;
            let dialogs_saved = dialogs(&read("home.csv")?)?;
            let no_save_dialogs = dialogs(&read("home_nosave.csv")?)?;
            let icons = tpl::parse(&read("homeBtnIcon.tpl")?)?;
            let icon_resources = brres::parse(&read("HomeBtnIcon.brtex")?)?
                .iter()
                .map(|g| g.resources.len())
                .sum();
            let (sequences, bank_samples) =
                sounds(crate::archive_files(read("HomeButtonSe.arc")?)?)?;
            let mut speaker_samples = BTreeMap::new();
            for (name, data) in crate::archive_files(read("SpeakerSe.arc")?)? {
                let n = home::speaker(&data)?.len();
                if !name.ends_with(".bwav") || n == 0 || speaker_samples.insert(name, n).is_some() {
                    return Err(Error("invalid HOME speaker clip".into()));
                }
            }
            if speaker_samples.is_empty() || icons.is_empty() || icon_resources == 0 {
                return Err(Error("missing HOME resources".into()));
            }
            let mut screens = BTreeMap::new();
            for language in LANGUAGES {
                let path = screen_path(language);
                let mut screen = LayoutArchive::default();
                let mut fonts = 0;
                for (name, data) in crate::archive_files(self.read_path(path)?)? {
                    let name = name.trim_start_matches("./");
                    if name.ends_with(".brfnt") {
                        if !self.fonts()?.contains_key(&format!("{path}/{name}")) {
                            return Err(Error(format!("missing HOME font {name}")));
                        }
                        fonts += 1;
                    } else {
                        screen.insert(name, &data)?;
                    }
                }
                if fonts == 0 || screen.layouts.is_empty() {
                    return Err(Error(format!("incomplete {path}")));
                }
                screens.insert(language.folder().to_owned(), screen);
            }
            Ok(HomeMenu {
                config,
                dialogs: dialogs_saved,
                no_save_dialogs,
                icons,
                icon_resources,
                speaker_samples,
                sequences,
                bank_samples,
                screens,
            })
        })
    }
}

/// Extended report, keeping the existing Integrity API and its layout counts stable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified {
    pub base: Integrity,
    pub fonts: usize,
    pub sheets: usize,
    pub mapped_codes: usize,
    pub home_screens: usize,
    pub home_sequences: usize,
    pub speaker_clips: usize,
    pub opening_members: usize,
    pub save_textures: usize,
    pub replay_frames: usize,
    pub input_samples: usize,
    pub input_transitions: usize,
}
