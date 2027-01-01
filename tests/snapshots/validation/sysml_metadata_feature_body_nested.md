# META
~~~ini
description=KerML 8.3.4.12.3 validateMetadataFeatureBody applies recursively: a feature nested in a metadata body feature must redefine a feature of the body feature it is nested in
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=8.3.4.12.3 validateMetadataFeatureBody
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:8.3.4.12.3:validateMetadataFeatureBody
type=file
~~~
# SOURCE
~~~sysml
package Tags {
    attribute stray;
    metadata def Tag {
        attribute detail {
            attribute level;
        }
    }
    part def Thing;

    // Conforming: the nested member redefines a feature of the body feature it is nested in.
    part good : Thing {
        @Tag {
            detail {
                level = 1;
            }
        }
    }

    // Invalid: the nested member redefines a feature outside the body feature.
    part bad : Thing {
        @Tag {
            detail {
                stray;
            }
        }
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_metadata_feature_body_nested.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "metadata_body_feature_invalid")
        (source "semantic")
        (range (start 22 16) (end 22 22))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/sysml_metadata_feature_body_nested.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "metadata_body_feature_invalid")
        (source "semantic")
        (range (start 22 16) (end 22 22))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:2bb6818d8f37c813ddad22e8fca621bbcd4f104e37c69d5de63b8ddd442424e0"))
  (declarations
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail"))) (kind attribute) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level"))) (kind attribute) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Thing")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (featureTyping (reference "Tag")) (metadataAnnotation (reference "Tag")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind ref) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "detail")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray"))))) (kind ref) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "stray")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Thing")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (featureTyping (reference "Tag")) (metadataAnnotation (reference "Tag")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind ref) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "detail")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level"))))) (kind ref) (membership (kind feature) (visibility default)) (feature-value (kind bind) (value (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (result (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))) (authored (membership (kind feature) (visibility default)) (relationships (redefinition (reference "level")))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (kind kerml-literal-integer) (membership (kind owning) (visibility default)) (facts (expression-result (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (kind kerml-feature) (membership (kind feature) (visibility default)) (facts (direction out)))
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::stray"))) (kind attribute) (membership (kind feature) (visibility default)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad"))) (kind featureTyping) (ordinal 0))
      (authored-target "Thing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind redefinition) (ordinal 0))
      (authored-target "detail")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray"))))) (kind redefinition) (ordinal 0))
      (authored-target "stray")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::stray")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good"))) (kind featureTyping) (ordinal 0))
      (authored-target "Thing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind redefinition) (ordinal 0))
      (authored-target "detail")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level"))))) (kind redefinition) (ordinal 0))
      (authored-target "level")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level")))))
  )
  (relationships
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad"))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind redefinition) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::stray"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray"))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good"))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind redefinition) (ordinal 0)))
    (relationship (kind redefinition) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level"))))) (kind redefinition) (ordinal 0)))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail"))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level"))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level"))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0))))) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (provenance implied))
  )
  (evaluation
    (evaluated (declaration (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (state literal) (value (kind integer) (integer 1)))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)))) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")))) (scopes any feature))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level")))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")))) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad")) (scopes any))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad")))
      (type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)))))
      (type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")))))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)))))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray")))))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")))))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::stray")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good")))
      (type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)))))
      (type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")) (provenance authored))
      (effective-type (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")) (source direct))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")))))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)))))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")))))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")))))
      (supertype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")))))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0)) (anonymous (kind kerml-feature) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0)))))
    )
    (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::stray")))
      (subtype (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray")))) (scopes any feature))
    )
)
~~~
# EXPRESSIONS
~~~sexpr
(expressions
  (declaration (id (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level")) (anonymous (kind kerml-literal-integer) (ordinal 0))))) (outcome resolved) (result-typing (status unsupported)) (literal (value (kind integer) (integer 1))))
)
~~~
# METADATA ANNOTATIONS
~~~sexpr
(metadata-annotations
  (annotation (element (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad"))) (form annotating-member) (definition (resolved (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))) (value (redefines (resolved (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))) (outcome not-applicable) (value (redefines (resolved (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::stray")))) (outcome not-applicable))))
  (annotation (element (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good"))) (form annotating-member) (definition (resolved (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))) (value (redefines (resolved (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))) (outcome not-applicable) (value (redefines (resolved (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level")))) (outcome resolved) (literal (value (kind integer) (integer 1))))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 19 15) (end 19 20)) (probe (position 19 15))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::bad"))) (kind featureTyping) (ordinal 0) (authored-target "Thing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 20 9) (end 20 12)) (probe (position 20 9))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 20 9) (end 20 12)) (probe (position 20 9))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 21 12) (end 21 18)) (probe (position 21 12))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind redefinition) (ordinal 0) (authored-target "detail")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 22 16) (end 22 21)) (probe (position 22 16))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "bad")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "stray"))))) (kind redefinition) (ordinal 0) (authored-target "stray")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::stray")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 10 16) (end 10 21)) (probe (position 10 16))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::good"))) (kind featureTyping) (ordinal 0) (authored-target "Thing")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Thing")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 11 9) (end 11 12)) (probe (position 11 9))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 11 9) (end 11 12)) (probe (position 11 9))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "Tag")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 12 12) (end 12 18)) (probe (position 12 12))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail"))))) (kind redefinition) (ordinal 0) (authored-target "detail")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail")))))
    )
  )
  (query (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (range (start 13 16) (end 13 21)) (probe (position 13 16))
    (reference (id (source (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (path (named (kind package) (name "Tags")) (named (kind part) (name "good")) (anonymous (kind metadata) (ordinal 0)) (named (kind ref) (name "detail")) (named (kind ref) (name "level"))))) (kind redefinition) (ordinal 0) (authored-target "level")
      (outcome (status resolved) (target (node (document "memory://snapshot/sysml_metadata_feature_body_nested.md") (qualified-name "Tags::Tag::detail::level")))))
    )
  )
)
~~~
