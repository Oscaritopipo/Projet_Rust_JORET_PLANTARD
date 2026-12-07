//! Adversaire contrôlé par l'ordinateur.
//!
//! L'IA garde une distance de combat, se décale sans cesse de haut en bas pour
//! esquiver, utilise ses sorts quand ils peuvent toucher et rentre se soigner
//! quand elle est presque morte.

use bevy::prelude::*;

use crate::*;

#[derive(Component)]
pub struct Ia {
    graine: u32,
    decalage: f32,  // décalage vertical actuel pour esquiver
    minuterie: f32, // temps avant de changer de décalage
}

impl Default for Ia {
    fn default() -> Self {
        Self {
            graine: 0x9E37_79B9,
            decalage: 0.0,
            minuterie: 0.0,
        }
    }
}

impl Ia {
    /// Nombre pseudo-aléatoire entre 0 et 1 (xorshift).
    fn hasard(&mut self) -> f32 {
        self.graine ^= self.graine << 13;
        self.graine ^= self.graine >> 17;
        self.graine ^= self.graine << 5;
        (self.graine % 10_000) as f32 / 10_000.0
    }
}

pub fn penser(
    time: Res<Time>,
    mut ias: Query<(&Champion, &mut Ordres, &mut Ia)>,
    adversaires: Query<&Champion, Without<Ia>>,
) {
    let (Ok((moi, mut ordres, mut ia)), Ok(ennemi)) = (ias.single_mut(), adversaires.single())
    else {
        return;
    };
    *ordres = Ordres {
        visee: ennemi.pos,
        ..default()
    };
    if !moi.vivant() {
        return;
    }
    if !ennemi.vivant() {
        ordres.destination = Some(Vec2::ZERO); // attendre au centre
        return;
    }

    ia.minuterie -= time.delta_secs();
    if ia.minuterie <= 0.0 {
        ia.minuterie = 0.5 + ia.hasard() * 0.7;
        ia.decalage = (ia.hasard() - 0.5) * 220.0;
    }

    let distance = moi.pos.distance(ennemi.pos);
    let sante = moi.pv / PV_MAX;
    let sante_ennemi = ennemi.pv / PV_MAX;

    // Presque morte et en retard : retour à la base, en ruée si l'ennemi colle.
    if sante < 0.25 && sante_ennemi > sante + 0.1 {
        let base = moi.equipe.apparition();
        ordres.destination = Some(base);
        if distance < 300.0 {
            ordres.visee = base;
            ordres.sorts[2] = true;
        }
        return;
    }

    // Se placer à distance de tir, du côté de sa propre base,
    let cote = if moi.pos.x > ennemi.pos.x { 1.0 } else { -1.0 };
    // Sans jamais entrer dans la zone d'apparition adverse.
    let limite = -moi.equipe.apparition().x.signum() * 1250.0;
    let x = ennemi.pos.x + cote * 260.0;
    let x = if limite < 0.0 {
        x.max(limite)
    } else {
        x.min(limite)
    };
    let place = Vec2::new(x, ennemi.pos.y + ia.decalage);
    ordres.destination = Some(place);

    ordres.attaque = distance <= ATTAQUE.portee + RAYON;
    ordres.sorts[0] = distance <= CROISSANT.portee;
    ordres.sorts[1] = distance <= MAREE_RAYON + RAYON;
    ordres.sorts[2] = (330.0..520.0).contains(&distance) && sante > sante_ennemi;
    ordres.sorts[3] = distance < 350.0 && (sante < 0.6 || sante_ennemi < 0.5);
}
