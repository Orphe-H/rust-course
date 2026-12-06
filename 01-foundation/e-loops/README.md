# Cours : Les boucles : `for`, `while`, `loop`

1. **`loop` : boucle infinie**

`loop` répète son bloc **pour toujours**. Il faut impérativement un `break` pour en sortir.

```rust
fn main() {
    let mut compteur = 0;

    loop {
        compteur += 1;
        if compteur == 3 {
            break;
        }
    }

    println!("{}", compteur); // 3
}
```

`loop` peut aussi **retourner une valeur** avec `break` :

```rust
fn main() {
    let mut n = 0;

    let resultat = loop {
        n += 1;
        if n > 10 {
            break n * 2;
        }
    };

    println!("{}", resultat); // 22
}
```

C'est utile quand tu ne sais pas à l'avance quand arrêter : on « cherche » jusqu'à trouver, puis on renvoie la trouvaille.

2. **`while` : boucle conditionnelle**

`while` teste une condition **à chaque tour** et s'arrête dès qu'elle devient fausse.

```rust
fn main() {
    let mut restant = 3;

    while restant > 0 {
        println!("{}…", restant);
        restant -= 1;
    }

    println!("Décollage !");
}
```

`while` = « continue tant que ». Si la condition est déjà fausse au départ, le bloc ne s'exécute jamais.

3. **`for` : la boucle de tous les jours**

`for` parcourt une séquence : un compteur, un itérateur, une collection.

```rust
fn main() {
    // bornes : 0 inclus, 5 exclu
    for i in 0..5 {
        println!("{}", i); // 0 1 2 3 4
    }

    // borne inclusive avec ..=
    for i in 1..=3 {
        println!("{}", i); // 1 2 3
    }

    // parcourir un tableau
    let notes = [12, 15, 9];

    for note in notes {
        println!("{}", note);
    }
}
```

Pour modifier les éléments ou éviter de les copier, on parcourt **par référence** :

```rust
let notes = [12, 15, 9];

for note in &notes {
    println!("{}", note);
}
```

4. **`break` et `continue`**

- `break` sort **immédiatement** de la boucle ;
- `continue` passe **au tour suivant**, en sautant le reste du bloc.

```rust
for i in 1..=10 {
    if i % 2 != 0 {
        continue; // on saute les impairs
    }
    println!("{}", i); // 2 4 6 8 10
}
```

5. **Sortir d'une boucle imbriquée : les étiquettes**

Quand des boucles se imbriquent, `break` ne sort que de la boucle interne. On peut **étiqueter** une boucle avec un nom précédé d'une apostrophe :

```rust
fn main() {
    'externe: for i in 0..5 {
        for j in 0..5 {
            if i * j > 6 {
                println!(" trouvé : {} × {}", i, j);
                break 'externe;
            }
        }
    }
}
```

Sans l'étiquette, la boucle interne aurait recommencé et le programme aurait continué à tourner.

6. **Quelle boucle choisir ?**

| Situation | Boucle |
|-----------|--------|
| Tu connais le nombre de tours ou tu parcours une collection | `for` |
| Tu connais une condition d'arrêt, pas le nombre de tours | `while` |
| Tu ne sais vraiment pas quand t'arrêter (recherche, menu) | `loop` + `break` |

En pratique, commence toujours par `for` : c'est la plus sûre (impossible d'oublier d'avancer le compteur et de créer une boucle infinie).

**À retenir**

- `loop` tourne à l'infini : `break` est obligatoire, et il peut retourner une valeur.
- `while` teste sa condition avant chaque tour.
- `for` parcourt une plage (`0..5`, `1..=5`) ou une collection — c'est le choix par défaut.
- `continue` saute le tour, `break` sort de la boucle.
- Une étiquette `'nom` permet de cibler une boucle imbriquée.

**À consulter**

- The **Rust Programming Language**, chapitre 3.5 : **Control Flow** (sections *Repeating with Loops*, *Looping Through a Collection with for*, *Comparing loop to while and for*).

Lis cette ressource **après** avoir tenté l'exercice, pas avant.

# Exercice

## Partie 1 : `loop` et `break` avec valeur

Écris un `loop` qui incrémente un compteur et qui, dès qu'il atteint 5, sort en renvoyant le double du compteur via `break`. Stocke cette valeur dans une variable et affiche-la.

## Partie 2 : `while`

Écris un compte à rebours de 5 à 1 avec `while`, qui affiche chaque valeur puis `"Décollage !"`. Vérifie que la boucle s'arrête bien (sinon, c'est que ta condition ne devient jamais fausse : lis le code à voix haute).

## Partie 3 : `for`

1. Avec un `for`, affiche la table de multiplication de 7 (de 7 × 1 à 7 × 10).
2. Avec un `for`, calcule et affiche la somme des entiers de 1 à 100.
3. Parcours le tableau `let notes = [12, 9, 15, 7];` **par référence** et affiche chaque note suivie de `" / 20"`.

## Partie 4 : `break` et `continue`

Affiche tous les entiers de 1 à 20, **sauf** les multiples de 3 : utilise `continue` pour les sauter, et un compteur + `break` pour t'arrêter après le dernier affiché. Compte le nombre d'affichages et vérifie qu'il est bien de 14 (1 à 20, moins les 6 multiples de 3).

## Partie 5 : boucles imbriquées

Cherche le premier couple d'entiers `(i, j)` avec `i` de 1 à 5 et `j` de 1 à 5 dont le produit est strictement supérieur à 10. Sors des **deux** boucles d'un coup avec une étiquette et affiche le couple trouvé.

**Pour valider**, réponds dans tes propres mots :

- Quelle est la différence entre `loop` et `while` ? Dans quel cas choisis-tu l'un plutôt que l'autre ?
- Pourquoi préfère-t-on `for` pour parcourir une collection ?
- Que fait `continue` là où `break` ferait autre chose ?
