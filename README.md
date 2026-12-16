# Arène des Flux 

Duel 1 contre 1 sur une seule voie :1v1 face à l'IA. 

## Lancer

```
cargo run --release
```

## Commandes

| Action | Touche |
| --- | --- |
| Se déplacer | clic droit (maintenu : suit la souris) |
| Attaquer vers la souris | clic gauche ou Espace |
| Croissant : lame perçante | A |
| Marée lunaire : blesse et attire l'ennemi proche | Z |
| Pas d'ombre : ruée vers la souris | E |
| Pleine lune : vol de vie, résistance et vitesse pendant 6 s | R |
| Rejouer après la fin | Entrée |

## Règles

- Réapparition 5 s après chaque mort, avec 2 s d'invulnérabilité.
- Les sorts coûtent du flux (barre bleue), qui se régénère avec le temps.
- Toutes les valeurs sont en constantes en haut de `src/main.rs`.

## Code

| Fichier | Rôle |
| --- | --- |
| `src/main.rs` | règles : champions, déplacements, tirs, sorts, dégâts, score |
| `src/ia.rs` | comportement de l'adversaire |
| `src/affichage.rs` | carte, sprites, barres de vie, caméra et interface |
