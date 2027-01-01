# META
~~~ini
description=A typing nested in a typed feature names a member of that feature's type
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=Local name resolution includes inheritedMemberships from every general Type, the feature's types included (8.2.3.5.3, 8.3.3.1)
type=file
libraries=none
~~~
# SOURCE
~~~sysml
package P {
    part def Cart {
        attribute def CartInput;
    }
    part def Pusher :> Cart;
    part cart : Cart {
        attribute input : CartInput;
        part nested {
            attribute deep : CartInput;
        }
    }
    part pusher : Pusher {
        attribute input : CartInput;
    }
    part loose {
        attribute input : CartInput;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/inherited_scope_from_feature_typing.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 7 8) (end 9 9))
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 14 4) (end 16 5))
      )
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 15 26) (end 15 35))
      )
    )
  )
)
~~~
# EXPECTED SEMANTICS
~~~sexpr
(fixture-semantics
  (relationship
    (kind feature_typing)
    (source "P::cart::input")
    (target "P::Cart::CartInput")
    (provenance authored)
    (outcome resolved))
  (relationship
    (kind feature_typing)
    (source "P::cart::nested::deep")
    (target "P::Cart::CartInput")
    (provenance authored)
    (outcome resolved))
  (relationship
    (kind feature_typing)
    (source "P::pusher::input")
    (target "P::Cart::CartInput")
    (provenance authored)
    (outcome resolved)))
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/inherited_scope_from_feature_typing.md"
    (diagnostics
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 7 8) (end 9 9))
      )
      (diagnostic
        (severity information)
        (code "untyped_part_usage")
        (source "semantic")
        (range (start 14 4) (end 16 5))
      )
      (diagnostic
        (severity error)
        (code "unresolved_type_reference")
        (source "semantic")
        (range (start 15 26) (end 15 35))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:eb858e9292be4c518fa475ed96c5e4db91d9083990b5bc12aee5ce12ac618f46"))
  (declarations
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput"))) (kind attribute-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher"))) (kind part-def) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (specialization (reference "Cart")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Cart")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "CartInput")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "CartInput")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose"))) (kind part) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose::input"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "CartInput")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Pusher")))))
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input"))) (kind attribute) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "CartInput")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher"))) (kind specialization) (ordinal 0))
      (authored-target "Cart")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart"))) (kind featureTyping) (ordinal 0))
      (authored-target "Cart")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input"))) (kind featureTyping) (ordinal 0))
      (authored-target "CartInput")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep"))) (kind featureTyping) (ordinal 0))
      (authored-target "CartInput")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose::input"))) (kind featureTyping) (ordinal 0))
      (authored-target "CartInput")
      (outcome (status unresolved)))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher"))) (kind featureTyping) (ordinal 0))
      (authored-target "Pusher")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher")))))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input"))) (kind featureTyping) (ordinal 0))
      (authored-target "CartInput")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")))))
  )
  (relationships
    (relationship (kind specialization) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher"))) (kind specialization) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose::input"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input"))) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")))
      (subtype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")))
      (subtype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input")) (scopes any))
      (subtype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep")) (scopes any))
      (subtype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher")))
      (supertype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart")))
      (type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")) (source direct))
      (supertype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input")))
      (featured-by (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart")))
      (type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (source direct))
      (supertype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested")))
      (featured-by (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart")))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep")))
      (featured-by (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested")))
      (type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (source direct))
      (supertype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose::input")))
      (featured-by (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose")))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher")))
      (type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher")) (source direct))
      (supertype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")) (scopes any))
      (supertype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input")))
      (featured-by (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher")))
      (type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (provenance authored))
      (effective-type (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (source direct))
      (supertype (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")) (scopes any))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/inherited_scope_from_feature_typing.md") (range (start 4 23) (end 4 27)) (probe (position 4 23))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher"))) (kind specialization) (ordinal 0) (authored-target "Cart")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_from_feature_typing.md") (range (start 5 16) (end 5 20)) (probe (position 5 16))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart"))) (kind featureTyping) (ordinal 0) (authored-target "Cart")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_from_feature_typing.md") (range (start 6 26) (end 6 35)) (probe (position 6 26))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::input"))) (kind featureTyping) (ordinal 0) (authored-target "CartInput")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_from_feature_typing.md") (range (start 8 29) (end 8 38)) (probe (position 8 29))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::cart::nested::deep"))) (kind featureTyping) (ordinal 0) (authored-target "CartInput")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_from_feature_typing.md") (range (start 15 26) (end 15 35)) (probe (position 15 26))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::loose::input"))) (kind featureTyping) (ordinal 0) (authored-target "CartInput")
      (outcome (status unresolved)))
    )
  )
  (query (document "memory://snapshot/inherited_scope_from_feature_typing.md") (range (start 11 18) (end 11 24)) (probe (position 11 18))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher"))) (kind featureTyping) (ordinal 0) (authored-target "Pusher")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Pusher")))))
    )
  )
  (query (document "memory://snapshot/inherited_scope_from_feature_typing.md") (range (start 12 26) (end 12 35)) (probe (position 12 26))
    (reference (id (source (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::pusher::input"))) (kind featureTyping) (ordinal 0) (authored-target "CartInput")
      (outcome (status resolved) (target (node (document "memory://snapshot/inherited_scope_from_feature_typing.md") (qualified-name "P::Cart::CartInput")))))
    )
  )
)
~~~
