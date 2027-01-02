# META
~~~ini
description=Item definition modifiers
type=file
~~~
# SOURCE
~~~sysml
package ItemDefinitionModifiers {
    abstract item def AbstractItem;
    item def ConcreteItem;
    variation item def VariationItem;
    abstract part def AbstractPart;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/item_definition_modifiers.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:68f138d7506ddb2553453c5edf5ae7c6df41e09888709bcdb0840447912a41cf"))
  (declarations
    (declaration (id (node (document "memory://snapshot/item_definition_modifiers.md") (qualified-name "ItemDefinitionModifiers"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_definition_modifiers.md") (qualified-name "ItemDefinitionModifiers::AbstractItem"))) (kind item-def) (membership (kind owning) (visibility default)) (facts (modifiers abstract)))
    (declaration (id (node (document "memory://snapshot/item_definition_modifiers.md") (qualified-name "ItemDefinitionModifiers::AbstractPart"))) (kind part-def) (membership (kind owning) (visibility default)) (facts (modifiers abstract)))
    (declaration (id (node (document "memory://snapshot/item_definition_modifiers.md") (qualified-name "ItemDefinitionModifiers::ConcreteItem"))) (kind item-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/item_definition_modifiers.md") (qualified-name "ItemDefinitionModifiers::VariationItem"))) (kind item-def) (membership (kind owning) (visibility default)) (facts (modifiers variation) (implied-modifiers abstract)))
  )
  (references
  )
  (relationships
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
)
~~~
# NAVIGATION
~~~sexpr
(navigation
)
~~~
