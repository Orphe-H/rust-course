# Cours : Les conditions : `if`, `else`, `match`, comparaisons

1. **La structure `if`**

Une condition teste une valeur et n'exécute un bloc que si le test est vrai.

```rust
fn main() {
    let temperature = 22;

    if temperature > 25 {
        println!("il fait chaud");
    }
}
```

Le bloc entre `{ }` est obligatoire, même pour une seule ligne. La condition, elle, doit être **exactement un `bool`** : Rust ne convertit jamais un nombre ni une chaîne en booléen.

```rust
let n = 1;
if n { }       // ❌ n n'est pas un bool
if n == 1 { }  // ✅
```

2. **`else` et `else if`**

```rust
let note = 14;

if note >= 10 {
    println!("réussite");
} else {
    println!("échec");
}
```

Pour plus de deux cas, on enchaîne avec `else if` :

```rust
let temperature = 8;

if temperature < 0 {
    println!("gel");
} else if temperature < 15 {
    println!("froid");
} else if temperature < 25 {
    println!("doux");
} else {
    println!("chaud");
}
```

**Attention** : les conditions sont testées **dans l'ordre**, et **seul le premier bloc vrai** s'exécute. Ici, `8` est `< 15` mais aussi `< 25` : c'est le premier test qui gagne.

3. **Les comparaisons**

Les opérateurs sont `==`, `!=`, `<`, `>`, `<=`, `>=`. Ils fonctionnent sur les nombres, les `bool`, les `char`, et même sur le texte (comparaison alphabetique) :

```rust
let a = "chat";
let b = "chien";

println!("{}", a == b); // false
println!("{}", a < b);  // true : "chat" vient avant "chien"
```

Rust refuse de mélanger les types dans une comparaison : `1 == 1.0` ne compile pas, il faut convertir d'un côté ou de l'autre.

4. **Combiner des conditions : `&&`, `||`, `!`**

```rust
let age = 30;

if age >= 18 && age <= 65 {   // ET : les deux doivent être vraies
    println!("âge actif");
}

if age < 18 || age > 65 {     // OU : au moins une vraie
    println!("hors tranche");
}

if !(age == 30) {             // NON : inverse le résultat
    println!("âge différent de 30");
}
```

`&&` est plus prioritaire que `||` : `a && b || c` se lit `(a && b) || c`. En cas de doute, ajoute des parenthèses.

5. **`if` comme expression**

Un `if` peut produire une valeur, exactement comme une fonction :

```rust
fn main() {
    let n = -5;

    let signe = if n > 0 { "+" } else if n < 0 { "-" } else { "0" };

    println!("{}{}", signe, n);
}
```

Les deux branches doivent alors retourner **le même type** (ici les deux sont des `&str`). Si tu oublies le `else`, la branche sans condition retourne `()` et la compilation échoue.

6. **L'équivalent du ternaire : `if / else` en assignation**

Dans beaucoup de langages (JavaScript, C, PHP, Java...), le ternaire s'écrit `condition ? a : b`. **Rust n'a pas cet opérateur.** Il n'en a pas besoin : un `if / else` est déjà une expression (section 5), donc on l'écrit simplement à droite d'un `=`.

```javascript
// JavaScript : ternaire
const statut = age >= 18 ? "majeur" : "mineur";
```

```rust
// Rust : if / else en assignation
let statut = if age >= 18 { "majeur" } else { "mineur" };
```

Exemple complet :

```rust
fn main() {
    let age = 20;

    let statut = if age >= 18 { "majeur" } else { "mineur" };

    println!("{}", statut); // majeur
}
```

Quand c'est plus long, on l'écrit sur plusieurs lignes, ce qui reste très lisible :

```rust
let message = if note >= 10 {
    "réussite"
} else {
    "échec"
};
```

Chaque branche peut contenir plusieurs lignes : **la dernière expression, sans `;`, est la valeur retournée** (comme pour une fonction).

```rust
let montant = 150;

let frais = if montant > 100 {
    let taux = 5;
    montant * taux / 100   // pas de ; : c'est la valeur de la branche
} else {
    0
};
```

**Les règles à respecter**

- Le `else` est **obligatoire** : sans lui, il n'y aurait pas de valeur quand la condition est fausse.
- Les deux branches doivent retourner **le même type**.
- Pas de `;` après la valeur d'une branche, mais un `;` après l'accolade fermante, car c'est la fin du `let`.

```rust
let a = if true { 1 } else { "un" };      // ❌ i32 d'un côté, &str de l'autre
let b = if true { "majeur"; } else { "mineur"; }; // ❌ le ; transforme la valeur en ()
```

On peut enchaîner avec `else if` pour simuler plusieurs ternaires imbriqués, mais au-delà de deux ou trois cas, un `match` (section suivante) est plus lisible.

7. **`match` : comparer une valeur à plusieurs cas**

`match` prend une valeur et la compare, dans l'ordre, à une série de **motifs** (_patterns_). Chaque ligne est un **bras** (_arm_) de la forme `motif => résultat`.

```rust
fn main() {
    let jour = 3;

    match jour {
        1 => println!("lundi"),
        2 => println!("mardi"),
        3 => println!("mercredi"),
        _ => println!("autre jour"),
    }
}
```

Le motif `_` est le **joker** : il correspond à n'importe quelle valeur non traitée par les bras précédents. Chaque bras se termine par une virgule.

**Le `match` doit être exhaustif**

Contrairement à un `if / else if` où le `else` final est facultatif, un `match` doit couvrir **tous les cas possibles**. Si un cas manque, le programme ne compile pas.

```rust
let n = 3;

match n {
    1 => println!("un"),
    2 => println!("deux"),
    // ❌ erreur : non-exhaustive patterns, les autres valeurs ne sont pas traitées
}
```

C'est l'un des gros avantages de `match` : le compilateur t'oblige à penser à tous les cas. Le bras `_ => ...` règle le problème.

**Plusieurs motifs dans un même bras : `|` et `..=`**

On peut regrouper plusieurs valeurs avec `|` (OU), ou une plage de valeurs avec `..=` (bornes incluses) :

```rust
let jour = 6;

match jour {
    1..=5 => println!("semaine"),
    6 | 7 => println!("week-end"),
    _ => println!("jour invalide"),
}
```

**Les gardes : ajouter une condition à un bras**

Un bras peut être suivi d'un `if` (une _garde_). Le nom placé comme motif récupère la valeur testée :

```rust
let temperature = 8;

match temperature {
    t if t < 0 => println!("gel"),
    t if t < 15 => println!("froid"),
    t if t < 25 => println!("doux"),
    _ => println!("chaud"),
}
```

Comme avec `else if`, les bras sont testés **dans l'ordre** et **seul le premier qui correspond** s'exécute.

**`match` comme expression**

Comme `if`, un `match` produit une valeur. Tous les bras doivent alors retourner **le même type** :

```rust
let jour = 3;

let nom = match jour {
    1 => "lundi",
    2 => "mardi",
    3 => "mercredi",
    _ => "autre jour",
};

println!("{}", nom);
```

Remarque le `;` après l'accolade fermante : c'est la fin de l'instruction `let`.

**`if` ou `match` ?**

- `if / else if` : pour des conditions quelconques, qui n'ont pas forcément de lien entre elles.
- `match` : pour comparer **une seule valeur** à plusieurs cas, avec la garantie que rien n'est oublié.

**À retenir**

- La condition d'un `if` doit être un `bool` : pas de « truthy » comme dans d'autres langages.
- `else if` : le premier bloc vrai gagne, les suivants ne sont pas évalués.
- `&&`, `||`, `!` combinent les conditions ; `&&` est prioritaire.
- Un `if` peut être une expression (il retourne une valeur), à condition que les branches aient le même type.
- Rust n'a pas d'opérateur ternaire `? :` : on utilise `let x = if condition { a } else { b };`, avec un `else` obligatoire et deux branches du même type.
- `match` compare une valeur à des motifs, dans l'ordre : le premier qui correspond gagne.
- Un `match` doit être **exhaustif** : `_` couvre tous les cas restants.
- `|` regroupe des valeurs, `..=` désigne une plage, et une garde (`if`) ajoute une condition à un bras.
- Un `match` peut être une expression : tous ses bras doivent retourner le même type.

**À consulter**

- The **Rust Programming Language**, chapitre 3.5 : **Control Flow** (sections _if Expressions_ et _Repeating with Loops_ pour la suite du chapitre). La sous-section _Using `if` in a `let` Statement_ correspond à l'équivalent du ternaire.
- The **Rust Programming Language**, chapitre 6.2 : **The `match` Control Flow Construct** (tu y verras aussi comment `match` s'utilise avec `Option` et `Result`, ce qui te servira plus tard).

Lis ces ressources **après** avoir tenté l'exercice, pas avant.

# Exercice

## Partie 1 : un `if` simple

1. Déclare une variable `reussite` de type `bool` écrite explicitement, et une variable `note` entière de ton choix.
2. Écris un `if / else` qui affiche `"admis"` si `reussite` est vraie, `"ajourné"` sinon.
3. Essaie volontairement `if note { }`, lis l'erreur du compilateur, puis corrige avec une comparaison.

## Partie 2 : `else if`

Écris un programme qui affiche la catégorie d'une `temperature` entière :

- `< 0` → `gel`
- `< 15` → `froid`
- `< 25` → `doux`
- sinon → `chaud`

Teste avec `-3`, `8`, `20` et `31`, et vérifie que chaque valeur n'affiche bien qu'un seul message.

## Partie 3 : comparer du texte

1. Déclare deux `&str` : `"chat"` et `"chien"`.
2. Affiche le résultat de `==`, de `!=` et de `<`.
3. Remplace `"chien"` par `"chat"` et observe le changement.

## Partie 4 : conditions combinées

Avec `a = 5` et `b = 10`, affiche le résultat de `a < b && b < 20`, de `a > b || b > 5`, et de `!(a == b)`. Ajoute des parenthèses pour rendre l'ordre d'évaluation explicite, puis retire-les et vérifie que le résultat ne change pas.

## Partie 5 : `if` expression

Déclare un entier `n` (essaie `-5`, `0` et `7`). Construis avec un seul `if` la variable `signe` contenant `"+"`, `"-"` ou `"0"`, puis affiche le nombre signé. Essaie d'oublier le `else` et lis l'erreur.

## Partie 6 : l'équivalent du ternaire

1. Déclare un entier `age`. Avec un seul `if / else` en assignation, construis la variable `statut` qui vaut `"majeur"` si `age >= 18`, `"mineur"` sinon, puis affiche-la.
2. Écris ce `if / else` une première fois sur une seule ligne, puis sur plusieurs lignes, et vérifie que le résultat est identique.
3. Déclare un entier `montant`. Construis `frais` : `montant * 5 / 100` si `montant > 100`, sinon `0`. Les deux branches doivent être du même type.
4. Provoque volontairement deux erreurs et lis les messages : d'abord un `;` après `"majeur"` dans la première branche, puis deux branches de types différents (par exemple `"majeur"` et `0`).

## Partie 7 : `match` simple

1. Déclare un entier `n` et écris un `match` qui affiche `"un"`, `"deux"` ou `"trois"` selon sa valeur, et `"autre"` pour tout le reste.
2. Retire le bras `_`, lance `cargo build` et lis l'erreur **en entier** : note ce que le compilateur te dit de manquant. Puis remets le bras.

## Partie 8 : `|` et `..=`

Écris un `match` sur une `note` entière :

- `0..=9` → `"échec"`
- `10..=20` → `"réussite"`
- tout le reste → `"note invalide"`

Ajoute ensuite un bras qui regroupe avec `|` deux notes précises de ton choix (par exemple `"repêchage"` pour `8 | 9`) et vérifie à quel endroit tu dois le placer pour qu'il soit atteint.

## Partie 9 : gardes

Refais la Partie 2 (catégorie de température) avec un `match` et des gardes. Teste avec `-3`, `8`, `20` et `31` et vérifie que tu obtiens exactement les mêmes résultats qu'avec `else if`.

## Partie 10 : `match` expression

Déclare un entier `jour` (de `1` à `7`). Construis avec un seul `match` la variable `nom` contenant le nom du jour (`"lundi"`, `"mardi"`, etc., et `"jour invalide"` sinon), puis affiche-la. Essaie de faire retourner un `&str` dans un bras et un nombre dans un autre, et lis l'erreur.

**Pour valider**, réponds dans tes propres mots :

- Pourquoi `if n { }` ne compile-t-il pas alors que `if n == 1 { }` fonctionne ?
- Dans un enchaînement `if / else if / else`, combien de blocs peuvent s'exécuter, et lequel ?
- À quoi sert un `if` utilisé à droite d'un `=` ?
- Rust n'a pas d'opérateur ternaire : par quoi le remplace-t-on, et quelles sont les deux règles à respecter (`else` et types des branches) ?
- Pourquoi un `match` refuse-t-il de compiler quand un cas n'est pas traité, et à quoi sert le motif `_` ?
- Dans quel cas préfères-tu `match` à un enchaînement `if / else if` ?
