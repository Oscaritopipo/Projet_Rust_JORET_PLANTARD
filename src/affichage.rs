//! Tout ce qui se voit : carte, sprites, barres de vie, caméra et interface.
//! Les règles (main.rs) ne connaissent pas l'affichage : ici, on habille les
//! entités de jeu dès leur création puis on recopie leur état à chaque image.

use bevy::{
    camera::ScalingMode,
    prelude::*,
    sprite::{Anchor, Text2dShadow},
};

use crate::*;

const HAUTEUR_VUE: f32 = 720.0;
const CARTE: Vec2 = Vec2::new(3800.0, 1000.0);
const TAILLES_TIRS: [Vec2; 3] = [
    Vec2::new(48.0, 22.0),
    Vec2::new(52.0, 76.0),
    Vec2::new(64.0, 64.0),
];
const OR: Color = Color::srgb(0.95, 0.78, 0.38);
const PANNEAU: Color = Color::srgba(0.04, 0.05, 0.1, 0.85);
const BLEU_FLUX: Color = Color::srgb(0.45, 0.6, 1.0);
const LARGEUR_BARRE: f32 = 72.0;

fn couleur(equipe: Equipe) -> Color {
    match equipe {
        Equipe::Bleue => Color::srgb(0.25, 0.6, 1.0),
        Equipe::Rouge => Color::srgb(1.0, 0.33, 0.3),
    }
}

pub struct AffichagePlugin;

impl Plugin for AffichagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Images>()
            .add_systems(Startup, (decor, interface))
            .add_systems(
                Update,
                (
                    (habiller_champions, habiller_tirs, habiller_ondes),
                    (
                        placer_champions,
                        placer_tirs,
                        animer_ondes,
                        camera,
                        mettre_a_jour_interface,
                    ),
                )
                    .chain(),
            );
    }
}

#[derive(Resource)]
struct Images {
    selene: Handle<Image>,
    tirs: [Handle<Image>; 3],
    icones: [Handle<Image>; 5],
    portrait: Handle<Image>,
    carte: Handle<Image>,
    ombre: Handle<Image>,
    anneau: Handle<Image>,
    aura: Handle<Image>,
    police: Handle<Font>,
    police_grasse: Handle<Font>,
}

impl FromWorld for Images {
    fn from_world(world: &mut World) -> Self {
        let s = world.resource::<AssetServer>();
        Self {
            selene: s.load("champions/selene.png"),
            tirs: ["basic", "crescent", "tide"]
                .map(|n| s.load(format!("projectiles/selene_{n}.png"))),
            icones: ["basic", "q", "w", "e", "r"].map(|n| s.load(format!("icons/selene_{n}.png"))),
            portrait: s.load("ui/portrait_selene.png"),
            carte: s.load("map/arena.png"),
            ombre: s.load("fx/shadow.png"),
            anneau: s.load("fx/ring.png"),
            aura: s.load("fx/fury.png"),
            police: s.load("fonts/Inter-SemiBold.otf"),
            police_grasse: s.load("fonts/Inter-Bold.otf"),
        }
    }
}

/// Partie d'un champion à mettre à jour (sprite, aura ou barre).
#[derive(Component)]
struct Piece {
    proprio: Entity,
    sorte: Sorte,
}

#[derive(Clone, Copy, PartialEq)]
enum Sorte {
    Corps,
    Aura,
    Pv,
    Flux,
}

/// Textes de l'interface qui changent pendant la partie.
#[derive(Component)]
enum Etiquette {
    Score,
    Message,
    Pv,
    Recharge(usize),
}

/// Jauges de l'interface (largeur ou hauteur en pourcentage).
#[derive(Component)]
enum Jauge {
    Pv,
    Flux,
    Voile(usize),
}

#[derive(Component)]
struct Icone(usize);

// --- Scène ----------------------------------------------------------------------
fn decor(mut commands: Commands, images: Res<Images>) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: HAUTEUR_VUE,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
    commands.spawn((
        Sprite {
            image: images.carte.clone(),
            custom_size: Some(CARTE),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

fn habiller_champions(
    mut commands: Commands,
    images: Res<Images>,
    nouveaux: Query<(Entity, &Champion, Has<Joueur>), Added<Champion>>,
) {
    for (entite, champion, joueur) in &nouveaux {
        let teinte = couleur(champion.equipe);
        let piece = |sorte| Piece {
            proprio: entite,
            sorte,
        };
        let image = |image: &Handle<Image>, taille: Vec2, couleur: Color| Sprite {
            image: image.clone(),
            custom_size: Some(taille),
            color: couleur,
            ..default()
        };
        commands
            .entity(entite)
            .insert((Transform::default(), Visibility::default()))
            .with_children(|p| {
                p.spawn((
                    image(
                        &images.ombre,
                        Vec2::new(70.0, 26.0),
                        Color::BLACK.with_alpha(0.5),
                    ),
                    Transform::from_xyz(0.0, 0.0, -0.3),
                ));
                p.spawn((
                    image(&images.anneau, Vec2::new(80.0, 30.0), teinte),
                    Transform::from_xyz(0.0, 0.0, -0.2),
                ));
                p.spawn((
                    piece(Sorte::Aura),
                    image(
                        &images.aura,
                        Vec2::splat(130.0),
                        Color::srgba(0.75, 0.8, 1.0, 0.8),
                    ),
                    Transform::from_xyz(0.0, 40.0, -0.1),
                    Visibility::Hidden,
                ));
                p.spawn((
                    piece(Sorte::Corps),
                    image(&images.selene, Vec2::splat(96.0), Color::WHITE),
                    Transform::from_xyz(0.0, 40.0, 0.0),
                ));
                p.spawn((
                    Sprite::from_color(
                        Color::BLACK.with_alpha(0.75),
                        Vec2::new(LARGEUR_BARRE + 4.0, 15.0),
                    ),
                    Transform::from_xyz(0.0, 100.0, 0.1),
                ));
                for (sorte, y, hauteur, couleur) in [
                    (Sorte::Pv, 102.0, 8.0, teinte),
                    (Sorte::Flux, 96.0, 3.0, BLEU_FLUX),
                ] {
                    p.spawn((
                        piece(sorte),
                        Sprite::from_color(couleur, Vec2::new(LARGEUR_BARRE, hauteur)),
                        Anchor::CENTER_LEFT,
                        Transform::from_xyz(-LARGEUR_BARRE / 2.0, y, 0.2),
                    ));
                }
                p.spawn((
                    Text2d::new(if joueur { "Vous" } else { "IA" }),
                    TextFont {
                        font: images.police_grasse.clone().into(),
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    Text2dShadow {
                        offset: Vec2::new(1.0, -1.0),
                        color: Color::BLACK.with_alpha(0.8),
                    },
                    Transform::from_xyz(0.0, 118.0, 0.2),
                ));
            });
    }
}

fn habiller_tirs(
    mut commands: Commands,
    images: Res<Images>,
    nouveaux: Query<(Entity, &Projectile), Added<Projectile>>,
) {
    for (entite, tir) in &nouveaux {
        commands.entity(entite).insert((
            Sprite {
                image: images.tirs[tir.tir.image].clone(),
                custom_size: Some(TAILLES_TIRS[tir.tir.image]),
                ..default()
            },
            Transform::from_translation(tir.pos.extend(20.0))
                .with_rotation(Quat::from_rotation_z(tir.direction.to_angle())),
        ));
    }
}

fn habiller_ondes(
    mut commands: Commands,
    images: Res<Images>,
    nouvelles: Query<(Entity, &Onde), Added<Onde>>,
) {
    for (entite, onde) in &nouvelles {
        commands.entity(entite).insert((
            Sprite {
                image: images.tirs[2].clone(),
                custom_size: Some(Vec2::splat(MAREE_RAYON * 2.0)),
                ..default()
            },
            Transform::from_translation(onde.pos.extend(5.0)),
        ));
    }
}

// --- Mise à jour des sprites -------------------------------------------------------
fn placer_champions(
    time: Res<Time>,
    mut champions: Query<(&Champion, &mut Transform, &mut Visibility)>,
    mut pieces: Query<(&Piece, &mut Sprite, &mut Transform, &mut Visibility), Without<Champion>>,
) {
    for (champion, mut transform, mut visible) in &mut champions {
        // Plus un champion est bas à l'écran, plus il est dessiné devant.
        transform.translation = champion.pos.extend(10.0 - champion.pos.y * 0.001);
        *visible = if champion.vivant() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let t = time.elapsed_secs();
    for (piece, mut sprite, mut transform, mut visible) in &mut pieces {
        let Ok((champion, _, _)) = champions.get(piece.proprio) else {
            continue;
        };
        match piece.sorte {
            Sorte::Corps => {
                sprite.flip_x = champion.vers_la_gauche;
                let souffle = (t * 3.0).sin() * 0.02;
                transform.scale = Vec3::new(1.0 - souffle, 1.0 + souffle, 1.0);
                let alpha = if champion.protection > 0.0 { 0.55 } else { 1.0 };
                let teinte = if champion.lune > 0.0 {
                    Color::srgb(0.8, 0.85, 1.3)
                } else {
                    Color::WHITE
                };
                sprite.color = teinte.with_alpha(alpha);
            }
            Sorte::Aura => {
                *visible = mps(time: Res<Time>, mut champions: Query<&mut Champion>) {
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
            *r = (*r - dt).max(0.0);if champion.lune > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                transform.rotation = Quat::from_rotation_z(t * 1.5);
            }
            Sorte::Pv => {
                sprite.custom_size = Some(Vec2::new(LARGEUR_BARRE * champion.pv / PV_MAX, 8.0))
            }
            Sorte::Flux => {
                sprite.custom_size = Some(Vec2::new(LARGEUR_BARRE * champion.flux / FLUX_MAX, 3.0))
            }
        }
    }
}

fn placer_tirs(mut tirs: Query<(&Projectile, &mut Transform)>) {
    for (tir, mut transform) in &mut tirs {
        transform.translation = tir.pos.extend(20.0);
    }
}

fn animer_ondes(
    time: Res<Time>,
    mut commands: Commands,
    mut ondes: Query<(Entity, &mut Onde, &mut Transform, &mut Sprite)>,
) {
    for (entite, mut onde, mut transform, mut sprite) in &mut ondes {
        onde.age += time.delta_secs();
        let avance = onde.age / 0.35;
        if avance >= 1.0 {
            commands.entity(entite).despawn();
            continue;
        }
        transform.scale = Vec3::splat(0.3 + 0.7 * avance);
        transform.rotation = Quat::from_rotation_z(-avance * 4.0);
        sprite.color = Color::WHITE.with_alpha(1.0 - avance);
    }
}

/// La caméra suit le joueur sans jamais sortir de la carte.
fn camera(
    time: Res<Time>,
    joueur: Query<&Champion, With<Joueur>>,
    fenetres: Query<&Window>,
    mut cameras: Query<&mut Transform, With<Camera2d>>,
) {
    let (Ok(champion), Ok(fenetre), Ok(mut transform)) =
        (joueur.single(), fenetres.single(), cameras.single_mut())
    else {
        return;
    };
    let demi_vue = Vec2::new(
        HAUTEUR_VUE / 2.0 * fenetre.width() / fenetre.height().max(1.0),
        HAUTEUR_VUE / 2.0,
    );
    let borne = |v: f32, carte: f32, vue: f32| {
        if vue >= carte {
            0.0
        } else {
            v.clamp(vue - carte, carte - vue)
        }
    };
    let cible = Vec2::new(
        borne(champion.pos.x + 90.0, CARTE.x / 2.0, demi_vue.x),
        borne(champion.pos.y + 30.0, CARTE.y / 2.0, demi_vue.y),
    );
    let melange = 1.0 - (-6.0 * time.delta_secs()).exp();
    let z = transform.translation.z;
    transform.translation = transform
        .translation
        .truncate()
        .lerp(cible, melange)
        .extend(z);
}

// --- Interface ----------------------------------------------------------------------
fn texte(police: &Handle<Font>, taille: f32, couleur: Color, contenu: &str) -> impl Bundle {
    (
        Text::new(contenu),
        TextFont {
            font: police.clone().into(),
            font_size: FontSize::Px(taille),
            ..default()
        },
        TextColor(couleur),
    )
}

fn panneau(node: Node) -> impl Bundle {
    (
        Node {
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..node
        },
        BackgroundColor(PANNEAU),
        BorderColor::all(OR.with_alpha(0.55)),
    )
}

/// Ligne absolue sur toute la largeur de l'écran, pour centrer son contenu.
fn ligne(haut: Val, bas: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        top: haut,
        bottom: bas,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn interface(mut commands: Commands, images: Res<Images>) {
    let (police, grasse) = (&images.police, &images.police_grasse);
    // Score en haut.
    commands
        .spawn(ligne(Val::Px(10.0), Val::Auto))
        .with_children(|l| {
            l.spawn(panneau(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(22.0), Val::Px(6.0)),
                ..default()
            }))
            .with_children(|p| {
                p.spawn((Etiquette::Score, texte(grasse, 26.0, Color::WHITE, "")));
                p.spawn(texte(
                    police,
                    12.0,
                    OR,
                    &format!("Premier à {ELIMINATIONS_POUR_GAGNER} éliminations"),
                ));
            });
        });
    // Message au centre (réapparition, victoire).
    commands
        .spawn(ligne(Val::Percent(30.0), Val::Auto))
        .with_child((Etiquette::Message, texte(grasse, 34.0, OR, "")));
    // Aide en bas à gauche.
    commands.spawn((
        texte(police, 13.0, Color::WHITE.with_alpha(0.75), "Clic droit : se déplacer\nClic gauche ou Espace : attaquer\nA Z E R : sorts (visée souris)"),
        Node { position_type: PositionType::Absolute, left: Val::Px(14.0), bottom: Val::Px(12.0), ..default() },
    ));
    // Barre d'action en bas : portrait, vie, flux et sorts.
    commands
        .spawn(ligne(Val::Auto, Val::Px(10.0)))
        .with_children(|l| {
            l.spawn(panneau(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(14.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            }))
            .with_children(|p| {
                p.spawn((
                    ImageNode::new(images.portrait.clone()),
                    Node {
                        width: Val::Px(64.0),
                        height: Val::Px(64.0),
                        ..default()
                    },
                ));
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|c| {
                    c.spawn(texte(grasse, 16.0, OR, "Sélène · Lame lunaire"));
                    for (jauge, hauteur, couleur) in [
                        (Jauge::Pv, 16.0, couleur(Equipe::Bleue)),
                        (Jauge::Flux, 8.0, BLEU_FLUX),
                    ] {
                        let fond = Node {
                            width: Val::Px(240.0),
                            height: Val::Px(hauteur),
                            justify_content: JustifyContent::Center,
                            ..default()
                        };
                        c.spawn((fond, BackgroundColor(Color::BLACK.with_alpha(0.7))))
                            .with_children(|b| {
                                let plein = Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(0.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                };
                                let est_pv = matches!(jauge, Jauge::Pv);
                                b.spawn((jauge, plein, BackgroundColor(couleur)));
                                if est_pv {
                                    b.spawn((Etiquette::Pv, texte(grasse, 12.0, Color::WHITE, "")));
                                }
                            });
                    }
                });
                for i in 0..5 {
                    p.spawn((
                        Icone(i),
                        ImageNode::new(images.icones[i].clone()),
                        Node {
                            width: Val::Px(52.0),
                            height: Val::Px(52.0),
                            ..default()
                        },
                    ))
                    .with_children(|s| {
                        let couvre = Node {
                            position_type: PositionType::Absolute,
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        };
                        if i > 0 {
                            let voile = Node {
                                position_type: PositionType::Absolute,
                                bottom: Val::Px(0.0),
                                width: Val::Percent(100.0),
                                height: Val::Percent(0.0),
                                ..default()
                            };
                            s.spawn((
                                Jauge::Voile(i - 1),
                                voile,
                                BackgroundColor(Color::BLACK.with_alpha(0.65)),
                            ));
                            s.spawn(couvre).with_child((
                                Etiquette::Recharge(i - 1),
                                texte(grasse, 18.0, Color::WHITE, ""),
                            ));
                        }
                        let touche = ["Clic", "A", "Z", "E", "R"][i];
                        s.spawn((
                            texte(grasse, 11.0, OR, touche),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(4.0),
                                top: Val::Px(2.0),
                                ..default()
                            },
                        ));
                    });
                }
            });
        });
}

fn mettre_a_jour_interface(
    partie: Res<Partie>,
    joueur: Query<&Champion, With<Joueur>>,
    mut textes: Query<(&mut Text, &Etiquette)>,
    mut jauges: Query<(&mut Node, &Jauge)>,
    mut icones: Query<(&mut ImageNode, &Icone)>,
) {
    let Ok(moi) = joueur.single() else { return };
    for (mut texte, etiquette) in &mut textes {
        texte.0 = match etiquette {
            Etiquette::Score => format!("Vous   {}  –  {}   IA", partie.score[0], partie.score[1]),
            Etiquette::Pv => format!("{:.0} / {PV_MAX:.0}", moi.pv.ceil()),
            Etiquette::Recharge(i) if moi.recharges[*i] > 0.0 => {
                format!("{:.0}", moi.recharges[*i].ceil())
            }
            Etiquette::Recharge(_) => String::new(),
            Etiquette::Message => match partie.gagnant {
                Some(Equipe::Bleue) => "Victoire ! Appuyez sur Entrée pour rejouer".into(),
                Some(Equipe::Rouge) => "Défaite… Appuyez sur Entrée pour rejouer".into(),
                None if !moi.vivant() => format!("Réapparition dans {:.0} s", moi.mort.ceil()),
                None => String::new(),
            },
        };
    }
    for (mut node, jauge) in &mut jauges {
        match jauge {
            Jauge::Pv => node.width = Val::Percent(100.0 * moi.pv / PV_MAX),
            Jauge::Flux => node.width = Val::Percent(100.0 * moi.flux / FLUX_MAX),
            Jauge::Voile(i) => {
                node.height = Val::Percent(100.0 * moi.recharges[*i] / RECHARGES[*i])
            }
        }
    }
    // Sort trop cher en flux : icône bleutée.
    for (mut image, icone) in &mut icones {
        let manque_flux = icone.0 > 0 && moi.flux < COUTS[icone.0 - 1];
        image.color = if manque_flux {
            Color::srgb(0.45, 0.5, 0.9)
        } else {
            Color::WHITE
        };
    }
}
