# Journal des modifications

## 0.8.0 · 2026-12-14

- Un agent qui attend une pull request que GitHub fusionne seule (fusion automatique) s’affiche en tâche de fond au lieu de vous attendre (Squadron 0.91)

## 0.7.0 · 2026-12-11

- Le panneau Issues affiche la description et les commentaires d’une issue mis en forme comme sur GitHub : titres, listes, code, liens et images
- L’extension redemande son accès réseau : elle charge maintenant les images des issues depuis GitHub

## 0.6.1 · 2026-12-11

- Le panneau Issues s’ouvre bien plus vite quand un projet suit plusieurs dépôts
- Réglages des issues : choisir un dépôt garde votre recherche, Entrée ajoute le premier résultat, et l’ajout ne recharge plus tous les projets

## 0.6.0 · 2026-12-11

- Squadron peut publier un rapport de bug depuis Réglages › Dépannage directement en issue sur son dépôt GitHub, avec votre compte GitHub ou la CLI GitHub

## 0.5.0 · 2026-12-11

- Les issues GitHub, activées projet par projet dans Réglages › Extensions › GitHub : un bouton Issues ouvre les issues du dépôt du projet, celles qui vous sont assignées en premier
- Lire une issue et ses commentaires, la commenter, y lier une pull request, vous l’assigner, la fermer ou la rouvrir depuis le panneau
- Donner une issue à un agent : Nouvel agent s’ouvre lié à l’issue, et la pull request de l’agent remplace l’issue sur sa carte dès qu’elle est ouverte
- Les agents peuvent lister, lire, commenter et fermer les issues de leur projet avec les outils github_issues, github_issue, github_comment et github_close

## 0.4.1 · 2026-11-23

- Une pull request que vous avez déjà relue garde votre verdict dans la liste à relire, au lieu d’apparaître comme en attente de vous tant que la recherche de GitHub vous compte encore parmi les relecteurs demandés

## 0.4.0 · 2026-11-20

- Ouvrir depuis Squadron une pull request pour la branche poussée d’un agent, en brouillon quand le dépôt le permet, avec un message clair quand une pull request est déjà ouverte ou que la branche n’a aucun nouveau commit

## 0.3.0 · 2026-11-20

- La fusion d’une pull request utilise la méthode choisie dans Squadron, parmi celles que le dépôt et les règles de sa branche de base autorisent
- Squadron indique avant une fusion si GitHub supprimera la branche source, d’après le réglage « Automatically delete head branches » du dépôt, et quand une branche protégée est conservée

## 0.2.0 · 2026-11-19

- Les runs GitHub Actions indiquent la pull request qu’ils vérifient : Squadron affiche son numéro et son titre sur le run et le range dans « Checks de PR »

## 0.1.1 · 2026-11-19

- Les runs GitHub Actions s’affichent de nouveau pour les projets qui passent par la GitHub CLI
- La fusion d’une pull request prend une méthode autorisée par le dépôt et les règles de sa branche de base, quand votre méthode par défaut ne l’est pas

## 0.1.0 · 2026-11-18

- Les pull requests de vos projets GitHub dans Squadron : celle de la branche de chaque agent, celles à relire, les vôtres et les autres, avec leurs checks, leurs relecteurs et leurs conflits
- Des revues avec commentaires de ligne, résumé et verdict, des réponses aux remarques, des fils résolus affichés et résolus depuis Squadron, des fusions avec la méthode par défaut du dépôt, et le changement du titre et de la description
- Les runs GitHub Actions de chaque projet, avec une notification à la fin de chacun
- Des puces pour les liens de pull requests GitHub dans les conversations
- Un compte GitHub par propriétaire, avec un jeton à granularité fine vérifié avant d’être enregistré ; sans compte, la GitHub CLI prend le relais
