//! Arène des Flux, version simple : Sélène contre l'IA sur une seule voie.
//!
//! Le premier à 5 éliminations gagne. Ce fichier contient les règles du jeu,
//! `ia.rs` le comportement de l'adversaire et `affichage.rs` tout le visuel.

mod affichage;
mod ia;

use bevy::{prelude::*, window::PrimaryWindow};

// --- Terrain et partie --------------------------------------------------------
pub const DEMI_LONGUEUR: f32 = 1560.0; // zone jouable : x dans [-1560, 1560]
pub const DEMI_LARGEUR: f32 = 220.0; // et y dans [-220, 220]
pub const APPARITION_X: f32 = 1520.0;
pub const REAPPARITION: f32 = 5.0; // secondes
pub const PROTECTION: f32 = 2.0; // invulnérabilité après chaque apparition
pub const ELIMINATIONS_POUR_GAGNER: u32 = 5;
pub const RAYON: f32 = 28.0; // taille d'un champion pour les collisions

// --- Sélène -------------------------------------------------------------------
pub const PV_MAX: f32 = 690.0;
pub const REGEN_PV: f32 = 4.0;
pub const FLUX_MAX: f32 = 260.0;
pub const REGEN_FLUX: f32 = 6.0;
pub const VITESSE: f32 = 285.0;
pub const RECHARGE_ATTAQUE: f32 = 0.7;
pub const ATTAQUE: Tir = Tir {
    image: 0,
    degats: 49.0,
    vitesse: 900.0,
    portee: 340.0,
    rayon: 12.0,
    percant: false,
};
/// A : large lame perçante.
pub const CROISSANT: Tir = Tir {
    image: 1,
    degats: 72.0,
    vitesse: 900.0,
    portee: 400.0,
    rayon: 26.0,
    percant: true,
};
/// Z : blesse et attire l'ennemi s'il est proche.
pub const MAREE_DEGATS: f32 = 45.0;
pub const MAREE_RAYON: f32 = 175.0;
pub const MAREE_ATTRACTION: f32 = 110.0;
/// E : ruée rapide vers le curseur.
pub const RUEE_DISTANCE: f32 = 280.0;
pub const RUEE_VITESSE: f32 = 1500.0;
/// R : vol de vie, résistance, attaque et vitesse accrues.
pub const LUNE_DUREE: f32 = 6.0;
pub const LUNE_VOL_DE_VIE: f32 = 0.25;
pub const LUNE_DEGATS_SUBIS: f32 = 0.7;
pub const LUNE_ATTAQUE: f32 = 1.3;
pub const LUNE_VITESSE: f32 = 1.1;

pub const NOMS_SORTS: [&str; 4] = ["Croissant", "Marée lunaire", "Pas d'ombre", "Pleine lune"];
pub const RECHARGES: [f32; 4] = [4.5, 9.0, 6.5, 55.0];
pub const COUTS: [f32; 4] = [25.0, 40.0, 25.0, 80.0];
/// Positions physiques des touches A Z E R d'un clavier AZERTY.
const TOUCHES: [KeyCode; 4] = [KeyCode::KeyQ, KeyCode::KeyW, KeyCode::KeyE, KeyCode::KeyR];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Equipe {
    Bleue,
    Rouge,
}

impl Equipe {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn apparition(self) -> Vec2 {
        match self {
            Equipe::Bleue => Vec2::new(-APPARITION_X, 0.0),
            Equipe::Rouge => Vec2::new(APPARITION_X, 0.0),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Tir {
    pub image: usize,
    pub degats: f32,
    pub vitesse: f32,
    pub portee: f32,
    pub rayon: f32,
    pub percant: bool,
}

#[derive(Component)]
pub struct Champion {
    pub equipe: Equipe,
    pub pos: Vec2,
    pub pv: f32,
    pub flux: f32,
    pub recharge_attaque: f32,
    pub recharges: [f32; 4],
    pub lune: f32,                 // temps restant de Pleine lune
    pub ruee: Option<(Vec2, f32)>, // direction et distance restante
    pub mort: f32,                 // temps restant avant réapparition
    pub protection: f32,           // temps restant d'invulnérabilité
    pub destination: Option<Vec2>,
    pub vers_la_gauche: bool,
}

impl Champion {
    pub fn nouveau(equipe: Equipe) -> Self {
        Self {
            equipe,
            pos: equipe.apparition(),
            pv: PV_MAX,
            flux: FLUX_MAX,
            recharge_attaque: 0.0,
            recharges: [0.0; 4],
            lune: 0.0,
            ruee: None,
            mort: 0.0,
            protection: PROTECTION,
            destination: None,
            vers_la_gauche: equipe == Equipe::Rouge,
        }
    }
    pub fn vivant(&self) -> bool {
        self.mort <= 0.0
    }
}

/// Ce que le joueur (ou l'IA) demande à son champion pour cette image.
#[derive(Component, Default)]
pub struct Ordres {
    pub destination: Option<Vec2>,
    pub visee: Vec2,
    pub attaque: bool,
    pub sorts: [bool; 4],
}

#[derive(Component)]
pub struct Joueur;

#[derive(Component)]
pub struct Projectile {
    pub equipe: Equipe,
    pub pos: Vec2,
    pub direction: Vec2,
    pub reste: f32,
    pub tir: Tir,
    pub a_touche: bool,
}

/// Onde de la Marée lunaire (purement visuelle).
#[derive(Component)]
pub struct Onde {
    pub pos: Vec2,
    pub age: f32,
}

#[derive(Resource, Default)]
pub struct Partie {
    pub score: [u32; 2],
    pub gagnant: Option<Equipe>,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Arène des Flux : Sélène contre l'IA".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(affichage::AffichagePlugin)
        .init_resource::<Partie>()
        .add_systems(Startup, creer_champions)
        .add_systems(
            Update,
            (
                (ordres_joueur, ia::penser, agir, projectiles, temps)
                    .chain()
                    .run_if(|partie: Res<Partie>| partie.gagnant.is_none()),
                rejouer,
            )
                .chain(),
        )
        .run();
}

fn creer_champions(mut commands: Commands) {
    commands.spawn((Champion::nouveau(Equipe::Bleue), Ordres::default(), Joueur));
    commands.spawn((
        Champion::nouveau(Equipe::Rouge),
        Ordres::default(),
        ia::Ia::default(),
    ));
}

fn ordres_joueur(
    clavier: Res<ButtonInput<KeyCode>>,
    souris: Res<ButtonInput<MouseButton>>,
    fenetres: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut joueur: Query<&mut Ordres, With<Joueur>>,
) {
    let Ok(mut ordres) = joueur.single_mut() else {
        return;
    };
    let curseur = fenetres
        .single()
        .ok()
        .and_then(|f| f.cursor_position())
        .and_then(|c| {
            let (camera, transform) = cameras.single().ok()?;
            camera.viewport_to_world_2d(transform, c).ok()
        });
    if let Some(curseur) = curseur {
        ordres.visee = curseur;
    }
    ordres.destination = souris.pressed(MouseButton::Right).then_some(ordres.visee);
    ordres.attaque = clavier.pressed(KeyCode::Space) || souris.pressed(MouseButton::Left);
    for (sort, touche) in ordres.sorts.iter_mut().zip(TOUCHES) {
        *sort = clavier.just_pressed(touche);
    }
}

fn direction(de: Vec2, vers: Vec2) -> Vec2 {
    (vers - de).normalize_or(Vec2::X)
}

fn tirer(commands: &mut Commands, lanceur: &Champion, visee: Vec2, tir: Tir) {
    commands.spawn(Projectile {
        equipe: lanceur.equipe,
        pos: lanceur.pos,
        direction: direction(lanceur.pos, visee),
        reste: tir.portee,
        tir,
        a_touche: false,
    });
}

/// Inflige des dégâts, applique le vol de vie et compte les éliminations.
fn blesser(source: &mut Champion, cible: &mut Champion, degats: f32, partie: &mut Partie) {
    if !cible.vivant() || cible.protection > 0.0 {
        return;
    }
    let degats = if cible.lune > 0.0 {
        degats * LUNE_DEGATS_SUBIS
    } else {
        degats
    };
    cible.pv -= degats;
    if source.lune > 0.0 {
        source.pv = (source.pv + degats * LUNE_VOL_DE_VIE).min(PV_MAX);
    }
    if cible.pv <= 0.0 {
        cible.pv = 0.0;
        cible.mort = REAPPARITION;
        cible.lune = 0.0;
        cible.ruee = None;
        let score = &mut partie.score[source.equipe.index()];
        *score += 1;
        if *score >= ELIMINATIONS_POUR_GAGNER {
            partie.gagnant = Some(source.equipe);
        }
    }
}

/// Déplacements, attaques et sorts des deux champions.
fn agir(
    time: Res<Time>,
    mut commands: Commands,
    mut partie: ResMut<Partie>,
    mut champions: Query<(&mut Champion, &Ordres)>,
) {
    let dt = time.delta_secs();
    let mut liste: Vec<_> = champions.iter_mut().collect();
    let [(a, ordres_a), (b, ordres_b)] = liste.as_mut_slice() else {
        return;
    };
    agir_un(a, ordres_a, b, dt, &mut commands, &mut partie);
    agir_un(b, ordres_b, a, dt, &mut commands, &mut partie);
}

fn agir_un(
    moi: &mut Champion,
    ordres: &Ordres,
    ennemi: &mut Champion,
    dt: f32,
    commands: &mut Commands,
    partie: &mut Partie,
) {
    if !moi.vivant() {
        return;
    }
    if let Some(destination) = ordres.destination {
        moi.destination = Some(destination);
    }
    // Déplacement : la ruée a priorité sur la marche.
    if let Some((dir, reste)) = moi.ruee {
        let pas = (RUEE_VITESSE * dt).min(reste);
        moi.pos += dir * pas;
        moi.ruee = (reste - pas > 0.0).then_some((dir, reste - pas));
    } else if let Some(cible) = moi.destination {
        let vitesse = if moi.lune > 0.0 {
            VITESSE * LUNE_VITESSE
        } else {
            VITESSE
        };
        let ecart = cible - moi.pos;
        if ecart.length() <= vitesse * dt {
            moi.pos = cible;
            moi.destination = None;
        } else {
            moi.pos += ecart.normalize() * vitesse * dt;
        }
    }
    moi.pos = moi.pos.clamp(
        Vec2::new(-DEMI_LONGUEUR, -DEMI_LARGEUR),
        Vec2::new(DEMI_LONGUEUR, DEMI_LARGEUR),
    );
    if (ordres.visee.x - moi.pos.x).abs() > 4.0 {
        moi.vers_la_gauche = ordres.visee.x < moi.pos.x;
    }

    if ordres.attaque && moi.recharge_attaque <= 0.0 {
        tirer(commands, moi, ordres.visee, ATTAQUE);
        let vitesse = if moi.lune > 0.0 { LUNE_ATTAQUE } else { 1.0 };
        moi.recharge_attaque = RECHARGE_ATTAQUE / vitesse;
    }
    for sort in 0..4 {
        if !ordres.sorts[sort] || moi.recharges[sort] > 0.0 || moi.flux < COUTS[sort] {
            continue;
        }
        match sort {
            0 => tirer(commands, moi, ordres.visee, CROISSANT),
            1 => {
                commands.spawn(Onde {
                    pos: moi.pos,
                    age: 0.0,
                });
                let distance = moi.pos.distance(ennemi.pos);
                if ennemi.vivant() && distance <= MAREE_RAYON + RAYON {
                    let attraction = MAREE_ATTRACTION.min(distance - 2.0 * RAYON).max(0.0);
                    ennemi.pos += direction(ennemi.pos, moi.pos) * attraction;
                    blesser(moi, ennemi, MAREE_DEGATS, partie);
                }
            }
            2 => {
                moi.ruee = Some((direction(moi.pos, ordres.visee), RUEE_DISTANCE));
                moi.destination = None;
            }
            _ => moi.lune = LUNE_DUREE,
        }
        moi.flux -= COUTS[sort];
        moi.recharges[sort] = RECHARGES[sort];
    }
}

fn projectiles(
    time: Res<Time>,
    mut commands: Commands,
    mut partie: ResMut<Partie>,
    mut tirs: Query<(Entity, &mut Projectile)>,
    mut champions: Query<&mut Champion>,
) {
    let dt = time.delta_secs();
    for (entite, mut tir) in &mut tirs {
        let pas = tir.tir.vitesse * dt;
        let deplacement = tir.direction * pas;
        tir.pos += deplacement;
        tir.reste -= pas;
        let mut liste: Vec<_> = champions.iter_mut().collect();
        let [a, b] = liste.as_mut_slice() else { return };
        let (tireur, cible) = if a.equipe == tir.equipe {
            (a, b)
        } else {
            (b, a)
        };
        let touche =
            !tir.a_touche && cible.vivant() && tir.pos.distance(cible.pos) <= RAYON + tir.tir.rayon;
        if touche {
            blesser(tireur, cible, tir.tir.degats, &mut partie);
            tir.a_touche = true;
        }
        if tir.reste <= 0.0 || (touche && !tir.tir.percant) {
            commands.entity(entite).despawn();
        }
    }
}

/// Régénération, temps de recharge et réapparition.
fn temps(time: Res<Time>, mut champions: Query<&mut Champion>) {
    let dt = time.delta_secs();
    for mut c in &mut champions {
        if !c.vivant() {
            c.mort -= dt;
            if c.mort <= 0.0 {
                *c = Champion::nouveau(c.equipe);
            }
            continue;
        }
        c.pv = (c.pv + REGEN_PV * dt).min(PV_MAX);
        c.flux = (c.flux + REGEN_FLUX * dt).min(FLUX_MAX);
        c.recharge_attaque -= dt;
        c.lune = (c.lune - dt).max(0.0);
        c.protection = (c.protection - dt).max(0.0);
        for r in &mut c.recharges {
            *r = (*r - dt).max(0.0);
        }
    }
}

fn rejouer(
    clavier: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut partie: ResMut<Partie>,
    mut champions: Query<&mut Champion>,
    tirs: Query<Entity, With<Projectile>>,
) {
    if partie.gagnant.is_none() || !clavier.just_pressed(KeyCode::Enter) {
        return;
    }
    *partie = Partie::default();
    for mut c in &mut champions {
        *c = Champion::nouveau(c.equipe);
    }
    for tir in &tirs {
        commands.entity(tir).despawn();
    }
}
