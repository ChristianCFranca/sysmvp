# META
~~~ini
description=A unary operator takes an ExtentExpression, which is a PrimaryExpression (KerML 1.0 8.2.5.8.1 UnaryExpression = UnaryOperator ExtentExpression): a classification test with an implicit self operand (`@M`, `istype T`) is a ClassificationExpression and `not x` is a UnaryExpression, so `not @M` and `not not x` are syntax errors with the parenthesized fix named, while `not (@M)`, `@M and not (@N)`, `not (not (@M))` and `not (istype T)` parse
specification=OMG KerML 1.0 (formal/26-03-01), 8.2.5.8.1 Operator Expressions: "UnaryExpression : OperatorExpression = operator = UnaryOperator ownedRelationship += ExtentExpressionMember" and "ExtentExpression = ... | PrimaryExpression"; the self-operand ClassificationExpression alternatives are not PrimaryExpressions
specification_url=https://www.omg.org/spec/KerML/1.0/PDF
validation_rule=8.2.5.8.1 UnaryExpression
rule_id=kerml-1.0:8.2.5.8.1:unary-expression-operand
source_expectation=malformed
rule_family=validate
expectation=diagnostics
type=file
~~~
# SOURCE
~~~sysml
package Filters {
    metadata def Priority;
    metadata def Reviewed;
    part def A;
    package Invalid {
        public import Filters::*;
        filter not @Priority;
    }
    package Valid {
        public import Filters::*;
        filter @Reviewed and not (@Priority);
    }
    package AlsoValid {
        public import Filters::*;
        filter not (istype A);
    }
    package DoubleNegation {
        public import Filters::*;
        filter not not (@Priority);
    }
    package DoubleNegationValid {
        public import Filters::*;
        filter not (not (@Priority));
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/unary_operand_not_primary.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "unary_operand_not_primary")
        (source "parser")
        (range (start 6 15) (end 6 28))
      )
      (diagnostic
        (severity error)
        (code "unary_operand_not_primary")
        (source "parser")
        (range (start 18 15) (end 18 34))
      )
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/unary_operand_not_primary.md"
    (diagnostics
      (diagnostic
        (severity error)
        (code "unary_operand_not_primary")
        (source "parser")
        (range (start 6 15) (end 6 28))
      )
      (diagnostic
        (severity error)
        (code "unary_operand_not_primary")
        (source "parser")
        (range (start 18 15) (end 18 34))
      )
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness parse-recovery) (has-evaluation false) (source-digest "blake3:29f69b07ff6eed8cc2ef010c2b72eef9c11665b82c2303f344df2b1e28cfd968"))
  (declarations
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::A"))) (kind part-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::AlsoValid"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (typeCheckTarget (reference "A")))))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "AlsoValid")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility public)) (authored (membership (kind import) (visibility public)) (relationships (namespaceImport (reference "Filters") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::DoubleNegation"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "DoubleNegation")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility public)) (authored (membership (kind import) (visibility public)) (relationships (namespaceImport (reference "Filters") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::DoubleNegationValid"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (filterMetadataTest (reference "Priority")))))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "DoubleNegationValid")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility public)) (authored (membership (kind import) (visibility public)) (relationships (namespaceImport (reference "Filters") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Invalid"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "Invalid")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility public)) (authored (membership (kind import) (visibility public)) (relationships (namespaceImport (reference "Filters") (import (shape namespace) (recursive false))))))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Priority"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Reviewed"))) (kind metadata-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (kind package) (membership (kind owning) (visibility default)) (authored (membership (kind owning) (visibility default)) (relationships (filterMetadataTest (reference "Reviewed")) (filterMetadataTest (reference "Priority")))))
    (declaration (id (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "Valid")) (anonymous (kind import) (ordinal 0))))) (kind import) (membership (kind import) (visibility public)) (authored (membership (kind import) (visibility public)) (relationships (namespaceImport (reference "Filters") (import (shape namespace) (recursive false))))))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::AlsoValid"))) (kind typeCheckTarget) (ordinal 0))
      (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::A")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "AlsoValid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "DoubleNegation")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::DoubleNegationValid"))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "Priority")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Priority")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "DoubleNegationValid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "Invalid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (kind filterMetadataTest) (ordinal 0))
      (authored-target "Reviewed")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Reviewed")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (kind filterMetadataTest) (ordinal 1))
      (authored-target "Priority")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Priority")))))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "Valid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0))
      (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
  )
  (relationships
    (relationship (kind typeCheckTarget) (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::AlsoValid"))) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::A"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::AlsoValid"))) (kind typeCheckTarget) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::DoubleNegationValid"))) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Priority"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::DoubleNegationValid"))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Reviewed"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (kind filterMetadataTest) (ordinal 0)))
    (relationship (kind filterMetadataTest) (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Priority"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (kind filterMetadataTest) (ordinal 1)))
  )
  (evaluation
    (filter (owner (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::AlsoValid"))) (form package-import) (state non-constant) (start 14 15) (end 14 29))
    (filter (owner (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::DoubleNegationValid"))) (form package-import) (state unsupported) (start 22 15) (end 22 36))
    (filter (owner (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (form package-import) (state unsupported) (start 10 15) (end 10 44))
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
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 14 27) (end 14 28)) (probe (position 14 27))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::AlsoValid"))) (kind typeCheckTarget) (ordinal 0) (authored-target "A")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::A")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 13 22) (end 13 32)) (probe (position 13 22))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "AlsoValid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 17 22) (end 17 32)) (probe (position 17 22))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "DoubleNegation")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 22 26) (end 22 34)) (probe (position 22 26))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::DoubleNegationValid"))) (kind filterMetadataTest) (ordinal 0) (authored-target "Priority")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Priority")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 21 22) (end 21 32)) (probe (position 21 22))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "DoubleNegationValid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 5 22) (end 5 32)) (probe (position 5 22))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "Invalid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 10 16) (end 10 24)) (probe (position 10 16))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (kind filterMetadataTest) (ordinal 0) (authored-target "Reviewed")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Reviewed")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 10 35) (end 10 43)) (probe (position 10 35))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Valid"))) (kind filterMetadataTest) (ordinal 1) (authored-target "Priority")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters::Priority")))))
    )
  )
  (query (document "memory://snapshot/unary_operand_not_primary.md") (range (start 9 22) (end 9 32)) (probe (position 9 22))
    (reference (id (source (node (document "memory://snapshot/unary_operand_not_primary.md") (path (named (kind package) (name "Filters")) (named (kind package) (name "Valid")) (anonymous (kind import) (ordinal 0))))) (kind namespaceImport) (ordinal 0) (authored-target "Filters")
      (outcome (status resolved) (target (node (document "memory://snapshot/unary_operand_not_primary.md") (qualified-name "Filters")))))
    )
  )
)
~~~
