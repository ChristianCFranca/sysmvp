# META
~~~ini
description=KerML 7.4.14 FilterPackage: a filtered import (import X::*[condition]) imports only the memberships whose filter conditions hold, and its condition does not see the memberships it filters. A name that reaches a member only through filtered imports that exclude it is not visible (the Pilot reports it as a linking error)
specification=OMG KerML 1.0 (formal/26-03-01)
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=7.4.14 Filtering (FilterPackage imports only filtered memberships)
source_expectation=accepted
rule_family=validate
expectation=diagnostics
rule_id=kerml-1.0:7.4.14:FilterPackage
type=file
~~~
# SOURCE
~~~sysml
package Lib {
    metadata def Approved;
    part def A { @Approved; }
    part def B;
}
package App {
    private import Lib::*[@Approved];
    private import Lib::Approved;
    // Conforming: A carries the metadata the filter tests.
    part a : A;
    // Violating: B is excluded by the only import that could bring it in.
    part b : B;
}
package Qualified {
    private import Lib::*[@Approved];
    private import Lib::Approved;
    // Conforming: a qualified name does not go through the filtered import.
    part b : Lib::B;
}
package OwnFilter {
    // Violating: the filter's metadata test only sees Approved through the import it filters.
    private import Lib::*[@Approved];
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_filtered_import.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "filtered_import_excludes_member")
        (source "semantic")
        (range (start 11 13) (end 11 14))
      )
      (diagnostic
        (severity error)
        (code "filtered_import_excludes_member")
        (source "semantic")
        (range (start 21 27) (end 21 35))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/kerml_filtered_import.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "filtered_import_excludes_member")
        (source "semantic")
        (range (start 11 13) (end 11 14))
      )
      (diagnostic
        (severity error)
        (code "filtered_import_excludes_member")
        (source "semantic")
        (range (start 21 27) (end 21 35))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation false) (source-digest "blake3:8a477cff2f492f0dd4fd89aba41b3a91b2aabe7e456c93bc555c4a2a84aefaea"))
  (declarations
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (filterImport (reference "Lib") (import (shape filtered-namespace) (recursive false))) (filterMetadataTest (reference "Approved")))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (membershipImport (reference "Lib::Approved") (import (shape membership) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::a"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "A")))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::b"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "B")))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (kind metadata) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (featureTyping (reference "Approved")) (metadataAnnotation (reference "Approved")))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "OwnFilter"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (filterImport (reference "Lib") (import (shape filtered-namespace) (recursive false))) (filterMetadataTest (reference "Approved")))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (filterImport (reference "Lib") (import (shape filtered-namespace) (recursive false))) (filterMetadataTest (reference "Approved")))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 1))))) (kind import) (membership (kind import) (visibility private)) (authored (membership (kind import) (visibility private)) (relationships (membershipImport (reference "Lib::Approved") (import (shape membership) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified::b"))) (kind part) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Lib::B")))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 1))))) (kind membershipImport) (ordinal 0))
      (authored-target "Lib::Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (kind filterImport) (ordinal 0))
      (authored-target "Lib")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::a"))) (kind featureTyping) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::b"))) (kind featureTyping) (ordinal 0))
      (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0))
      (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0))
      (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (kind filterImport) (ordinal 0))
      (authored-target "Lib")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 1))))) (kind membershipImport) (ordinal 0))
      (authored-target "Lib::Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (kind filterImport) (ordinal 0))
      (authored-target "Lib")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified::b"))) (kind featureTyping) (ordinal 0))
      (authored-target "Lib::B")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")))))
  )
  (relationships
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::a"))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::a"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::b"))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::b"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0)))
    (relationship (kind metadataAnnotation) (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified::b"))) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified::b"))) (kind featureTyping) (ordinal 0)))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (form import) (state unsupported) (start 6 26) (end 6 35))
    (filter (owner (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (form import) (state unsupported) (start 21 26) (end 21 35))
    (filter (owner (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (form import) (state unsupported) (start 14 26) (end 14 35))
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::a")))
      (type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::b")))
      (type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A")))
      (subtype (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::a")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0)))))
      (type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))
      (subtype (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0)))) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")))
      (subtype (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::b")) (scopes any))
      (subtype (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified::b")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified::b")))
      (type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")) (provenance authored))
      (effective-type (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")) (source direct))
      (supertype (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")) (scopes any))
    )
)
~~~
# METADATA ANNOTATIONS
~~~sexpr
(metadata-annotations
  (annotation (element (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A"))) (form annotating-member) (definition (resolved (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 7 19) (end 7 32)) (probe (position 7 19))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 1))))) (kind membershipImport) (ordinal 0) (authored-target "Lib::Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 6 19) (end 6 36)) (probe (position 6 19))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (kind filterImport) (ordinal 0) (authored-target "Lib")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 6 27) (end 6 35)) (probe (position 6 27))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "App")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0) (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 9 13) (end 9 14)) (probe (position 9 13))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::a"))) (kind featureTyping) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::A")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 11 13) (end 11 14)) (probe (position 11 13))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "App::b"))) (kind featureTyping) (ordinal 0) (authored-target "B")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 2 18) (end 2 26)) (probe (position 2 18))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (kind featureTyping) (ordinal 0) (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 2 18) (end 2 26)) (probe (position 2 18))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Lib")) (named (kind part-def) (name "A")) (anonymous (kind metadata) (ordinal 0))))) (kind metadataAnnotation) (ordinal 0) (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 21 19) (end 21 36)) (probe (position 21 19))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (kind filterImport) (ordinal 0) (authored-target "Lib")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 21 27) (end 21 35)) (probe (position 21 27))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "OwnFilter")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0) (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 15 19) (end 15 32)) (probe (position 15 19))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 1))))) (kind membershipImport) (ordinal 0) (authored-target "Lib::Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 14 19) (end 14 36)) (probe (position 14 19))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (kind filterImport) (ordinal 0) (authored-target "Lib")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 14 27) (end 14 35)) (probe (position 14 27))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (path (named (kind package) (name "Qualified")) (anonymous (kind import) (ordinal 0))))) (kind filterMetadataTest) (ordinal 0) (authored-target "Approved")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::Approved")))))
    )
  )
  (query (document "memory://snapshot/kerml_filtered_import.md") (range (start 17 13) (end 17 19)) (probe (position 17 13))
    (reference (id (source (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Qualified::b"))) (kind featureTyping) (ordinal 0) (authored-target "Lib::B")
      (outcome (status resolved) (target (node (document "memory://snapshot/kerml_filtered_import.md") (qualified-name "Lib::B")))))
    )
  )
)
~~~
