# Cours : Les conditions : `if`, `else`, comparaisons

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

**À retenir**

- La condition d'un `if` doit être un `bool` : pas de « truthy » comme dans d'autres langages.
- `else if` : le premier bloc vrai gagne, les suivants ne sont pas évalués.
- `&&`, `||`, `!` combinent les conditions ; `&&` est prioritaire.
- Un `if` peut être une expression (il retourne une valeur), à condition que les branches aient le même type.

**À consulter**

- The **Rust Programming Language**, chapitre 3.5 : **Control Flow** (sections *if Expressions* et *Repeating with Loops* pour la suite du chapitre).

Lis cette ressource **après** avoir tenté l'exercice, pas avant.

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
3. Remplace `"`chien"` par `"chat"` et observe le changement.

## Partie 4 : conditions combinées

Avec `a = 5` et `b = 10`, affiche le résultat de `a < b && b < 20`, de `a > b || b > 5`, et de `!(a == b)`. Ajoute des parenthèses pour rendre l'ordre d'évaluation explicite, puis retire-les et vérifie que le résultat ne change pas.

## Partie 5 : `if` expression

Déclare un entier `n` (essaie `-5`, `0` et `7`). Construis avec un seul `if` la variable `signe` contenant `"+"`, `"-"` ou `"0"`, puis affiche le nombre signé. Essaie d'oublier le `else` et lis l'erreur.

**Pour valider**, réponds dans tes propres mots :

- Pourquoi `if n { }` ne compile-t-il pas alors que `if n == 1 { }` fonctionne ?
- Dans un enchaînement `if / else if / else`, combien de blocs peuvent s'exécuter, et lequel ?
- À quoi sert un `if` utilisé à droite d'un `=` ?
