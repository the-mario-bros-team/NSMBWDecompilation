mod atlas;
mod authored_actors;
mod campaign;
mod collision_window;
mod course_play;
mod environment;
mod rollback;
mod round19;
mod snapshot;

use super::{stage_file, valid_save};
use native_runtime::{
    Campaign, CampaignCourse, CollisionGrid, CourseId, CourseRole, CourseUnlockGraph, GameSession,
    MultiplayerMode, ProfileId, StageRuntime, UnlockEdge, Vec3,
};
use std::collections::BTreeMap;

fn course(world: u8, course: u8) -> CourseId {
    CourseId::new(world, course).unwrap()
}

fn point(x: f32, y: f32) -> Vec3 {
    Vec3 { x, y, z: 0.0 }
}

fn campaign_courses() -> Vec<CampaignCourse> {
    let mut courses = Vec::new();
    for world in 0..8 {
        for stage in 0..8 {
            courses.push(CampaignCourse {
                id: course(world, stage),
                role: match stage {
                    2 => CourseRole::Tower,
                    5 => CourseRole::Airship,
                    7 => CourseRole::Castle,
                    _ => CourseRole::Regular,
                },
                star_coins: 7,
                secret_exit: stage == 0,
            });
        }
        courses.push(CampaignCourse {
            id: course(8, world),
            role: CourseRole::StarRoad,
            star_coins: 7,
            secret_exit: false,
        });
    }
    courses
}

fn route_graph() -> CourseUnlockGraph {
    let mut graph = CourseUnlockGraph::default();
    for world in 0..8 {
        for stage in 0..7 {
            graph.add(UnlockEdge {
                from: course(world, stage),
                to: course(world, stage + 1),
                requires_secret: false,
            });
        }
        graph.add(UnlockEdge {
            from: course(world, 0),
            to: course(world, 3),
            requires_secret: true,
        });
        if world < 7 {
            graph.add(UnlockEdge {
                from: course(world, 7),
                to: course(world + 1, 0),
                requires_secret: false,
            });
        }
    }
    graph
}

fn session(graph: CourseUnlockGraph) -> GameSession {
    GameSession::new(&valid_save(), graph, CollisionGrid::new(32, 32)).unwrap()
}

fn campaign_session() -> GameSession {
    session(route_graph()).with_campaign(Campaign::new(campaign_courses()).unwrap())
}

fn stage() -> StageRuntime {
    StageRuntime::boot(stage_file(), BTreeMap::from([(7, ProfileId(0x123))])).unwrap()
}

fn enter(session: &mut GameSession, id: CourseId, players: u8) {
    session
        .enter_stage(id, stage(), players, MultiplayerMode::StoryCoop)
        .unwrap();
}

fn clear(session: &mut GameSession, id: CourseId, secret: bool, coins: u8) {
    enter(session, id, 1);
    session.clear_course(secret, coins, 10).unwrap();
    session.return_to_map();
}
