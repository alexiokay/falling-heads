//! One travel companion at a time. A first invitation spends rare ore,
//! switching a known friend is free. No gameplay state lives on the sprite.
use super::{Book, Toast};
use crate::{
    components::hero::{Hero, Parked},
    resources::{graphics_settings::GraphicsSettings, inventory::Inventory},
    states::GameState,
    systems::{launcher::LauncherPassenger, ui::almanac::Skin},
};
use bevy::{light::NotShadowCaster, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(crate) enum Friend {
    Pip,
    Clover,
    Glint,
    Dusk,
}
pub(crate) const FRIENDS: [Friend; 4] = [Friend::Pip, Friend::Clover, Friend::Glint, Friend::Dusk];

impl Friend {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Pip => "Pip  /  Finch",
            Self::Clover => "Clover  /  Bee",
            Self::Glint => "Glint  /  Moth",
            Self::Dusk => "Dusk  /  Bat",
        }
    }
    pub fn price(self) -> (&'static str, u32) {
        match self {
            Self::Pip => ("redstone", 2),
            Self::Clover => ("emerald", 1),
            Self::Glint => ("diamond", 1),
            Self::Dusk => ("netherite", 1),
        }
    }
    pub fn supply(self, pack: &Inventory) -> u32 {
        match self {
            Self::Pip => pack.redstone,
            Self::Clover => pack.emerald,
            Self::Glint => pack.diamond,
            Self::Dusk => pack.netherite,
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Friends {
    pub active: Option<Friend>,
    pub invited: [bool; 4],
    pub pollen: u8,
    pub dives: u8,
    pub hinted: bool,
}
impl Friends {
    pub fn valid(&self) -> bool {
        self.pollen < 6 && self.dives < 4 && self.active.is_none_or(|f| self.invited[f.index()])
    }
    pub fn description(&self, friend: Friend) -> String {
        match friend {
            Friend::Pip => "Gain 10 extra XP per defeated foe".into(),
            Friend::Clover => format!("Pick up 6 ore for 1 fruit     {} / 6", self.pollen),
            Friend::Glint => "Land a dive to recharge 1s faster".into(),
            Friend::Dusk => format!("Land 4 dives for 1 gold     {} / 4", self.dives),
        }
    }
    pub fn choose(&mut self, friend: Friend, pack: &mut Inventory) -> bool {
        let owns = &mut self.invited[friend.index()];
        if !*owns {
            let cost = friend.price().1;
            let source = match friend {
                Friend::Pip => &mut pack.redstone,
                Friend::Clover => &mut pack.emerald,
                Friend::Glint => &mut pack.diamond,
                Friend::Dusk => &mut pack.netherite,
            };
            let Some(left) = source.checked_sub(cost) else {
                return false;
            };
            *source = left;
            *owns = true;
        }
        self.active = (self.active != Some(friend)).then_some(friend);
        self.hinted = true;
        true
    }
    fn count_ore(&mut self, amount: u32) -> u32 {
        if self.active != Some(Friend::Clover) {
            return 0;
        }
        let total = u64::from(self.pollen) + u64::from(amount);
        self.pollen = (total % 6) as u8;
        (total / 6) as u32
    }
    pub(super) fn reward(
        book: &mut Book,
        pack: &mut Inventory,
        toast: &mut Toast,
        ore: u32,
        foes: u32,
        landed_with: Option<Friend>,
    ) -> u32 {
        let friends = &mut book.friends;
        let fruit = friends.count_ore(ore);
        if fruit > 0 {
            book.apples = book.apples.saturating_add(fruit);
            toast.small(&format!("Clover   +{fruit} fruit"));
        }
        if landed_with == Some(Friend::Dusk) {
            friends.dives += 1;
            if friends.dives == 4 {
                friends.dives = 0;
                pack.gold = pack.gold.saturating_add(1);
                toast.small("Dusk   +1 gold");
            }
        }
        if !friends.hinted && FRIENDS.into_iter().any(|f| f.supply(pack) >= f.price().1) {
            friends.hinted = true;
            toast.reward("K    Invite a travel friend".into());
        }
        if friends.active == Some(Friend::Pip) && foes > 0 {
            let xp = foes.saturating_mul(10);
            toast.small(&format!("Pip   +{xp} XP"));
            return xp;
        }
        0
    }
}

#[derive(Component)]
pub(crate) struct Companion;
#[derive(Resource)]
struct Wings([[Handle<StandardMaterial>; 4]; 4]);

fn prepare(
    mut commands: Commands,
    skin: Res<Skin>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let wings = skin.friends.clone().map(|poses| {
        poses.map(|image| {
            materials.add(StandardMaterial {
                base_color_texture: Some(image),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })
        })
    });
    commands.spawn((
        Companion,
        Mesh3d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial3d(wings[0][0].clone()),
        NotShadowCaster,
        Visibility::Hidden,
    ));
    commands.insert_resource(Wings(wings));
}

#[derive(Default)]
struct Flight {
    offset: Vec2,
    last: Option<Vec2>,
    time: f32,
}
impl Flight {
    fn position(&mut self, hero: Vec2, dt: f32, gentle: bool) -> (Vec2, usize) {
        let step = dt.clamp(0., 0.12);
        let before = self.last.replace(hero);
        let motion = before.map_or(Vec2::ZERO, |p| hero - p);
        self.time = (self.time + step) % 120.;
        let home = Vec2::new(-65., 48.);
        if gentle || before.is_none() || motion.length_squared() > 256. * 256. {
            self.offset = home;
        } else {
            // Chase from the left shoulder. Work in hero space so the familiar
            // can never trail below the frame, even when crossing a portal.
            let bob = Vec2::new((self.time * 2.7).sin() * 6., (self.time * 4.2).sin() * 7.);
            let drift = (motion / step.max(0.001) * 0.041).clamp_length_max(23.);
            let target = home + bob - drift;
            self.offset = self.offset.lerp(target, 1. - (-step * 11.).exp());
            self.offset.x = self.offset.x.min(-52.);
        }
        (
            hero + self.offset,
            if gentle {
                0
            } else {
                (self.time * 10.) as usize % 4
            },
        )
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn display(
    time: Res<Time<Virtual>>,
    book: Res<Book>,
    state: Res<State<GameState>>,
    settings: Res<GraphicsSettings>,
    wings: Res<Wings>,
    mut flight: Local<Flight>,
    hero: Query<
        &Transform,
        (
            With<Hero>,
            Without<Companion>,
            Without<Parked>,
            Without<LauncherPassenger>,
        ),
    >,
    mut sprite: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        With<Companion>,
    >,
) {
    let Ok((mut pose, mut visible, mut paint)) = sprite.single_mut() else {
        return;
    };
    let active = book.friends.active.filter(|_| {
        *state.get() == GameState::Playing && !settings.ascii_mode && !settings.ray_tracing
    });
    let (Some(kind), Ok(at)) = (active, hero.single()) else {
        if *visible != Visibility::Hidden {
            *visible = Visibility::Hidden;
            flight.last = None;
        }
        return;
    };
    let (pos, index) = flight.position(at.translation.xy(), time.delta_secs(), book.gentle);
    let texture = &wings.0[kind.index()][index];
    if &paint.0 != texture {
        paint.0 = texture.clone();
    }
    let next = Transform::from_translation(pos.extend(at.translation.z + 44.))
        .with_scale(Vec3::new(47., 47., 1.));
    if *pose != next {
        *pose = next;
    }
    if *visible != Visibility::Visible {
        *visible = Visibility::Visible;
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Startup, prepare)
        .add_systems(PostUpdate, display.before(TransformSystems::Propagate));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_invitation_spends_exact_ore_then_switching_and_rest_are_free() {
        let mut f = Friends::default();
        let mut pack = Inventory {
            redstone: 1,
            emerald: 1,
            diamond: 1,
            netherite: 1,
            ..default()
        };
        let before = pack;
        assert!(!f.choose(Friend::Pip, &mut pack));
        assert_eq!(f, Friends::default());
        assert_eq!(before, pack);
        pack.redstone += 1;
        for kind in FRIENDS {
            assert!(f.choose(kind, &mut pack));
            assert_eq!(f.active, Some(kind));
            assert!(f.valid());
        }
        assert_eq!(pack, Inventory::default());
        assert!(f.choose(Friend::Clover, &mut pack));
        assert!(f.choose(Friend::Clover, &mut pack));
        assert!(f.active.is_none());
        assert!(f.invited.iter().all(|v| *v));
        assert_eq!(pack, Inventory::default());
    }

    #[test]
    fn ore_carries_across_swaps_and_batches_without_rounding_or_wrap() {
        let mut f = Friends::default();
        let mut pack = Inventory {
            emerald: 1,
            ..default()
        };
        assert!(f.choose(Friend::Clover, &mut pack));
        assert_eq!(f.count_ore(11), 1);
        assert!(f.choose(Friend::Clover, &mut pack));
        assert_eq!(f.count_ore(10), 0);
        assert!(f.choose(Friend::Clover, &mut pack));
        assert_eq!(f.count_ore(1), 1);
        assert_eq!(f.pollen, 0);
        assert_eq!(f.count_ore(u32::MAX), u32::MAX / 6);
        assert!(f.valid());
    }

    #[test]
    fn a_single_active_friend_rewards_once_per_event_and_keeps_meters() {
        let mut b = Book::default();
        let mut pack = Inventory {
            netherite: 1,
            redstone: 2,
            emerald: 1,
            ..default()
        };
        let mut t = Toast::default();
        assert!(b.friends.choose(Friend::Dusk, &mut pack));
        for n in 0..4 {
            assert_eq!(pack.gold, 0);
            assert_eq!(b.friends.dives, n);
            assert_eq!(
                Friends::reward(&mut b, &mut pack, &mut t, 23, 1, Some(Friend::Dusk)),
                0
            );
        }
        assert_eq!(pack.gold, 1);
        assert_eq!(b.apples, 0);
        assert!(b.friends.choose(Friend::Pip, &mut pack));
        assert_eq!(Friends::reward(&mut b, &mut pack, &mut t, 13, 2, None), 20);
        assert_eq!(b.apples, 0);
        assert!(b.friends.choose(Friend::Clover, &mut pack));
        assert_eq!(Friends::reward(&mut b, &mut pack, &mut t, 13, 9, None), 0);
        assert_eq!((b.apples, b.friends.pollen), (2, 1));
    }

    #[test]
    fn sprite_snaps_across_teleports_and_has_a_still_option() {
        let mut f = Flight::default();
        let home = Vec2::new(-65., 48.);
        assert_eq!(f.position(Vec2::ZERO, 0., false).0, home);
        for tick in 1..420 {
            let at = Vec2::new(0., tick as f32 * -14.);
            let (p, frame) = f.position(at, 0.016, false);
            assert!(frame < 4 && p.x <= -52. && (at - p).length() < 112.);
        }
        let at = Vec2::new(900., 8000.);
        assert_eq!(f.position(at, 0.016, false).0, at + home);
        assert_eq!(f.position(at, 0.02, true), (at + home, 0));
    }
}
