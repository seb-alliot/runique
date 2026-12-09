# Évolutions prévues

Pistes pour les prochaines versions de l'admin Runique (builder `ModelAdmin`).

## Inlines admin

Éditer des modèles liés dans le formulaire parent, à la manière des inlines Django :

```rust
ModelAdmin::new()
    .form(|f| f.fields([Title, Status]))
    // futur :
    // .inline(lignes, |i| i.fk(CommandeId).fields([Produit, Qte]))
```

L'inline afficherait un tableau éditable (ajout, suppression, modification) dans la page create/edit du parent.

## CRUD public

Des vues génériques publiques (à la manière de Django), avec templates surchargeables. La forme de la déclaration reste à définir.

Routes visées : liste paginée, détail, create, edit, delete. Les templates du framework se surchargent bloc par bloc, comme ceux de l'admin.

## Filtres métier custom

Aujourd'hui le scope liste suit le gate (droits + ownership). Un crochet déclaratif pour un filtre métier (« commandes de ma région ») reste ouvert.

## Voir aussi

| Section | Description |
| --- | --- |
| [Mise en place](/docs/fr/admin/setup) | Câbler l'admin |
| [Builder ModelAdmin](/docs/fr/admin/declaration-macro) | API actuelle |
| [Permissions](/docs/fr/admin/permission) | Gate runtime |

## Revenir au sommaire

- [Sommaire Admin](/docs/fr/admin)
