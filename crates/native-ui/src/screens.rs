#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    SaveSelect,
    PlayerCount,
    ModeSelect,
    WorldMap,
    Stage,
    PauseMenu,
    CourseClear,
    GameOver,
    Options,
    CourseSelect,
    CharacterSelect,
    Controls,
    Credits,
    HintShop,
}

impl Screen {
    pub fn is_map(self) -> bool {
        matches!(self, Self::WorldMap | Self::CourseSelect)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Story,
    CoinBattle,
    FreeForAll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Confirm,
    Back,
    Next,
    Previous,
    Pause,
    Copy,
    Erase,
    QuickSave,
    Courses,
    Characters,
    Controls,
    Credits,
    Settings,
    Hints,
    Decrease,
    Increase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Character {
    Scout,
    Pilot,
    Diver,
    Runner,
}

impl Character {
    pub const ALL: [Self; 4] = [Self::Scout, Self::Pilot, Self::Diver, Self::Runner];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Scout => "Scout",
            Self::Pilot => "Pilot",
            Self::Diver => "Diver",
            Self::Runner => "Runner",
        }
    }

    fn cycle(self, forward: bool) -> Self {
        let index = self as usize;
        Self::ALL[(index + if forward { 1 } else { 3 }) % Self::ALL.len()]
    }
}

pub const PAUSE_OPTIONS: [&str; 4] = ["Resume", "World map", "Options", "Title"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenFlow {
    pub screen: Screen,
    pub save_slot: u8,
    pub player_count: u8,
    pub mode: GameMode,
    pub selected: u8,
    pub settings: crate::settings::Settings,
    pub quick_save_count: u32,
    pub copied_slots: Vec<(u8, u8)>,
    pub erased_slots: Vec<u8>,
    return_from_options: Screen,
    return_from_controls: (Screen, u8),
    return_from_characters: Screen,
    character_player: u8,
    character_preview: Character,
    pub characters: [Character; 4],
}

impl Default for ScreenFlow {
    fn default() -> Self {
        Self {
            screen: Screen::Title,
            save_slot: 0,
            player_count: 1,
            mode: GameMode::Story,
            selected: 0,
            settings: Default::default(),
            quick_save_count: 0,
            copied_slots: Vec::new(),
            erased_slots: Vec::new(),
            return_from_options: Screen::Title,
            return_from_controls: (Screen::Title, 0),
            return_from_characters: Screen::PlayerCount,
            character_player: 0,
            character_preview: Character::Scout,
            characters: Character::ALL,
        }
    }
}

impl ScreenFlow {
    pub fn handle(&mut self, action: MenuAction) {
        if action == MenuAction::Settings
            && matches!(self.screen, Screen::Title | Screen::PauseMenu)
        {
            self.open_options();
            return;
        }
        if action == MenuAction::Controls
            && matches!(
                self.screen,
                Screen::Title
                    | Screen::SaveSelect
                    | Screen::PlayerCount
                    | Screen::WorldMap
                    | Screen::CourseSelect
                    | Screen::PauseMenu
            )
        {
            self.open_controls();
            return;
        }
        match self.screen {
            Screen::Title => match action {
                MenuAction::Confirm if self.selected == 1 => self.open_controls(),
                MenuAction::Confirm => self.enter(Screen::SaveSelect),
                MenuAction::Next | MenuAction::Previous => self.selected = (self.selected + 1) % 2,
                _ => {}
            },
            Screen::SaveSelect => match action {
                MenuAction::Next => self.save_slot = (self.save_slot + 1) % 3,
                MenuAction::Previous => self.save_slot = (self.save_slot + 2) % 3,
                MenuAction::Confirm => self.enter(Screen::PlayerCount),
                MenuAction::Copy => self
                    .copied_slots
                    .push((self.save_slot, (self.save_slot + 1) % 3)),
                MenuAction::Erase => self.erased_slots.push(self.save_slot),
                MenuAction::QuickSave => {
                    self.quick_save_count += 1;
                    self.enter(Screen::WorldMap);
                }
                MenuAction::Back => self.enter(Screen::Title),
                _ => {}
            },
            Screen::PlayerCount => match action {
                MenuAction::Next => self.player_count = self.player_count % 4 + 1,
                MenuAction::Previous => self.player_count = (self.player_count + 2) % 4 + 1,
                MenuAction::Confirm => self.enter(Screen::ModeSelect),
                MenuAction::Characters => self.open_characters(),
                MenuAction::Back => self.enter(Screen::SaveSelect),
                _ => {}
            },
            Screen::ModeSelect => match action {
                MenuAction::Next => self.mode = next_mode(self.mode, true),
                MenuAction::Previous => self.mode = next_mode(self.mode, false),
                MenuAction::Confirm => self.enter(Screen::WorldMap),
                MenuAction::Back => self.enter(Screen::PlayerCount),
                _ => {}
            },
            Screen::WorldMap => match action {
                MenuAction::Hints => self.enter(Screen::HintShop),
                MenuAction::Courses => self.enter(Screen::CourseSelect),
                MenuAction::Characters => self.open_characters(),
                MenuAction::Confirm => self.enter(Screen::Stage),
                MenuAction::Pause => self.enter(Screen::PauseMenu),
                MenuAction::QuickSave => self.quick_save_count += 1,
                MenuAction::Back => self.enter(Screen::Title),
                _ => {}
            },
            Screen::CourseSelect => match action {
                MenuAction::Confirm => self.enter(Screen::Stage),
                MenuAction::Back | MenuAction::Courses => self.enter(Screen::WorldMap),
                _ => {}
            },
            Screen::CharacterSelect => self.choose_character(action),
            Screen::Controls => {
                if matches!(
                    action,
                    MenuAction::Back | MenuAction::Confirm | MenuAction::Controls
                ) {
                    let (screen, focus) = self.return_from_controls;
                    self.enter(screen);
                    self.selected = focus;
                }
            }
            Screen::Stage => match action {
                MenuAction::Pause => self.enter(Screen::PauseMenu),
                MenuAction::Confirm => self.enter(Screen::CourseClear),
                MenuAction::Back => self.enter(Screen::GameOver),
                _ => {}
            },
            Screen::PauseMenu => match action {
                MenuAction::Pause => self.enter(Screen::Stage),
                MenuAction::Back => self.enter(Screen::Stage),
                MenuAction::Next => self.selected = (self.selected + 1) % 4,
                MenuAction::Previous => self.selected = (self.selected + 3) % 4,
                MenuAction::Confirm => match self.selected {
                    0 => self.enter(Screen::Stage),
                    1 => self.enter(Screen::WorldMap),
                    2 => self.open_options(),
                    _ => self.enter(Screen::Title),
                },
                _ => {}
            },
            Screen::CourseClear => match action {
                MenuAction::Confirm => self.enter(Screen::WorldMap),
                MenuAction::Back => self.enter(Screen::WorldMap),
                _ => {}
            },
            Screen::GameOver => match action {
                MenuAction::Confirm => self.enter(Screen::SaveSelect),
                MenuAction::Back => self.enter(Screen::Title),
                _ => {}
            },
            Screen::Credits => match action {
                MenuAction::Back | MenuAction::Confirm => self.enter(Screen::WorldMap),
                _ => {}
            },
            Screen::Options => match action {
                MenuAction::Back => self.enter(self.return_from_options),
                MenuAction::Next => self.selected = (self.selected + 1) % 6,
                MenuAction::Previous => self.selected = (self.selected + 5) % 6,
                MenuAction::Confirm | MenuAction::Decrease | MenuAction::Increase => {
                    self.edit_setting(action)
                }
                _ => {}
            },
            Screen::HintShop => match action {
                MenuAction::Next => self.selected = (self.selected + 1) % 3,
                MenuAction::Previous => self.selected = (self.selected + 2) % 3,
                MenuAction::Back => self.enter(Screen::WorldMap),
                _ => {}
            },
        }
    }

    fn edit_setting(&mut self, action: MenuAction) {
        use crate::accessibility::HudPalette;
        let volume = |value: u8| {
            if action == MenuAction::Decrease {
                value.saturating_sub(1)
            } else {
                value.saturating_add(1).min(10)
            }
        };
        match self.selected {
            0 => self.settings.swap_jump_interact = !self.settings.swap_jump_interact,
            1 => self.settings.music = volume(self.settings.music),
            2 => self.settings.effects = volume(self.settings.effects),
            3 => {
                let palettes = [
                    HudPalette::Standard,
                    HudPalette::HighContrast,
                    HudPalette::Colorblind,
                ];
                let step = if action == MenuAction::Decrease { 2 } else { 1 };
                self.settings.palette = palettes[(self.settings.palette as usize + step) % 3];
            }
            4 => self.settings.captions = !self.settings.captions,
            5 if action == MenuAction::Confirm => self.enter(self.return_from_options),
            _ => {}
        }
    }

    /// Display a screen after the game controller completes its transition.
    pub fn enter(&mut self, screen: Screen) {
        self.screen = screen;
        self.selected = 0;
    }

    pub fn is_paused(&self) -> bool {
        match self.screen {
            Screen::PauseMenu => true,
            Screen::Options => self.return_from_options == Screen::PauseMenu,
            Screen::Controls => self.return_from_controls.0 == Screen::PauseMenu,
            _ => false,
        }
    }

    /// The current seat and the unconfirmed selection for that seat.
    pub fn character_focus(&self) -> Option<(u8, Character)> {
        (self.screen == Screen::CharacterSelect)
            .then_some((self.character_player, self.character_preview))
    }

    fn open_characters(&mut self) {
        self.return_from_characters = self.screen;
        self.character_player = 0;
        self.character_preview = self.characters[0];
        self.enter(Screen::CharacterSelect);
    }

    fn choose_character(&mut self, action: MenuAction) {
        let index = usize::from(self.character_player);
        match action {
            MenuAction::Next | MenuAction::Previous => {
                self.character_preview = self.character_preview.cycle(action == MenuAction::Next);
            }
            MenuAction::Confirm => {
                self.characters[index] = self.character_preview;
                if index + 1 < usize::from(self.player_count.clamp(1, 4)) {
                    self.character_player += 1;
                    self.character_preview = self.characters[index + 1];
                } else {
                    self.enter(self.return_from_characters);
                }
            }
            MenuAction::Back if index > 0 => {
                self.character_player -= 1;
                self.character_preview = self.characters[index - 1];
            }
            MenuAction::Back => self.enter(self.return_from_characters),
            _ => {}
        }
    }

    fn open_controls(&mut self) {
        self.return_from_controls = (self.screen, self.selected);
        self.enter(Screen::Controls);
    }

    fn open_options(&mut self) {
        self.return_from_options = self.screen;
        self.enter(Screen::Options);
    }
}

fn next_mode(mode: GameMode, forward: bool) -> GameMode {
    match (mode, forward) {
        (GameMode::Story, true) | (GameMode::FreeForAll, false) => GameMode::CoinBattle,
        (GameMode::CoinBattle, true) => GameMode::FreeForAll,
        (GameMode::CoinBattle, false) => GameMode::Story,
        (GameMode::FreeForAll, true) => GameMode::Story,
        (GameMode::Story, false) => GameMode::FreeForAll,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_enters_save_select() {
        let mut flow = ScreenFlow::default();
        flow.handle(MenuAction::Confirm);
        assert_eq!(flow.screen, Screen::SaveSelect);
    }

    #[test]
    fn save_slots_wrap_in_both_directions() {
        let mut flow = ScreenFlow {
            screen: Screen::SaveSelect,
            save_slot: 2,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Next);
        assert_eq!(flow.save_slot, 0);
        flow.handle(MenuAction::Previous);
        assert_eq!(flow.save_slot, 2);
    }

    #[test]
    fn save_select_copy_erase_and_quick_save_actions_are_tracked() {
        let mut flow = ScreenFlow {
            screen: Screen::SaveSelect,
            save_slot: 1,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Copy);
        flow.handle(MenuAction::Erase);
        flow.handle(MenuAction::QuickSave);
        assert_eq!(flow.copied_slots, vec![(1, 2)]);
        assert_eq!(flow.erased_slots, vec![1]);
        assert_eq!(flow.quick_save_count, 1);
        assert_eq!(flow.screen, Screen::WorldMap);
    }

    #[test]
    fn player_count_cycles_between_one_and_four() {
        let mut flow = ScreenFlow {
            screen: Screen::PlayerCount,
            player_count: 4,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Next);
        assert_eq!(flow.player_count, 1);
        flow.handle(MenuAction::Previous);
        assert_eq!(flow.player_count, 4);
    }

    #[test]
    fn menu_path_reaches_world_map() {
        let mut flow = ScreenFlow::default();
        for action in [
            MenuAction::Confirm,
            MenuAction::Confirm,
            MenuAction::Confirm,
            MenuAction::Confirm,
        ] {
            flow.handle(action);
        }
        assert_eq!(flow.screen, Screen::WorldMap);
    }

    #[test]
    fn mode_select_cycles_and_can_back_out() {
        let mut flow = ScreenFlow {
            screen: Screen::ModeSelect,
            mode: GameMode::FreeForAll,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Next);
        assert_eq!(flow.mode, GameMode::Story);
        flow.handle(MenuAction::Previous);
        assert_eq!(flow.mode, GameMode::FreeForAll);
        flow.handle(MenuAction::Back);
        assert_eq!(flow.screen, Screen::PlayerCount);
    }

    #[test]
    fn world_map_starts_stage_and_pause_resumes() {
        let mut flow = ScreenFlow {
            screen: Screen::WorldMap,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Confirm);
        assert_eq!(flow.screen, Screen::Stage);
        flow.handle(MenuAction::Pause);
        assert_eq!(flow.screen, Screen::PauseMenu);
        flow.handle(MenuAction::Pause);
        assert_eq!(flow.screen, Screen::Stage);
    }

    #[test]
    fn pause_options_return_to_pause_menu() {
        let mut flow = ScreenFlow {
            screen: Screen::PauseMenu,
            selected: 2,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Confirm);
        assert_eq!(flow.screen, Screen::Options);
        flow.handle(MenuAction::Back);
        assert_eq!(flow.screen, Screen::PauseMenu);
    }

    #[test]
    fn course_clear_returns_to_world_map() {
        let mut flow = ScreenFlow {
            screen: Screen::CourseClear,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Confirm);
        assert_eq!(flow.screen, Screen::WorldMap);
    }

    #[test]
    fn game_over_can_retry_or_quit_to_title() {
        let mut flow = ScreenFlow {
            screen: Screen::GameOver,
            ..ScreenFlow::default()
        };
        flow.handle(MenuAction::Confirm);
        assert_eq!(flow.screen, Screen::SaveSelect);
        flow.handle(MenuAction::Back);
        assert_eq!(flow.screen, Screen::Title);
    }
}

#[cfg(test)]
mod credits_tests {
    use super::*;
    #[test]
    fn credits_dismiss_to_world_map_by_both_actions() {
        for action in [MenuAction::Back, MenuAction::Confirm] {
            let mut flow = ScreenFlow::default();
            flow.enter(Screen::Credits);
            flow.handle(action);
            assert_eq!(flow.screen, Screen::WorldMap);
        }
    }
}

#[cfg(test)]
mod options_tests {
    use super::*;

    #[test]
    fn controls_audio_and_display_can_be_edited_in_one_options_visit() {
        let mut flow = ScreenFlow::default();
        flow.handle(MenuAction::Settings);
        flow.handle(MenuAction::Confirm);
        assert!(flow.settings.swap_jump_interact);
        flow.handle(MenuAction::Next);
        flow.handle(MenuAction::Decrease);
        assert_eq!(flow.settings.music, 9);
        flow.handle(MenuAction::Next);
        flow.handle(MenuAction::Next);
        flow.handle(MenuAction::Increase);
        assert_eq!(
            flow.settings.palette,
            crate::accessibility::HudPalette::HighContrast
        );
        flow.handle(MenuAction::Back);
        assert_eq!(flow.screen, Screen::Title);
    }
}
