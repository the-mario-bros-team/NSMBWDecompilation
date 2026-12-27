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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenFlow {
    pub screen: Screen,
    pub save_slot: u8,
    pub player_count: u8,
    pub mode: GameMode,
    pub selected: u8,
    pub quick_save_count: u32,
    pub copied_slots: Vec<(u8, u8)>,
    pub erased_slots: Vec<u8>,
    return_from_options: Screen,
}

impl Default for ScreenFlow {
    fn default() -> Self {
        Self {
            screen: Screen::Title,
            save_slot: 0,
            player_count: 1,
            mode: GameMode::Story,
            selected: 0,
            quick_save_count: 0,
            copied_slots: Vec::new(),
            erased_slots: Vec::new(),
            return_from_options: Screen::Title,
        }
    }
}

impl ScreenFlow {
    pub fn handle(&mut self, action: MenuAction) {
        match self.screen {
            Screen::Title => match action {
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
                MenuAction::Confirm => self.enter(Screen::Stage),
                MenuAction::Pause => self.enter(Screen::PauseMenu),
                MenuAction::QuickSave => self.quick_save_count += 1,
                MenuAction::Back => self.enter(Screen::Title),
                _ => {}
            },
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
            Screen::Options => match action {
                MenuAction::Back | MenuAction::Confirm => self.enter(self.return_from_options),
                MenuAction::Next => self.selected = (self.selected + 1) % 5,
                MenuAction::Previous => self.selected = (self.selected + 4) % 5,
                _ => {}
            },
        }
    }

    /// Display a screen after the game controller completes its transition.
    pub fn enter(&mut self, screen: Screen) {
        self.screen = screen;
        self.selected = 0;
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
