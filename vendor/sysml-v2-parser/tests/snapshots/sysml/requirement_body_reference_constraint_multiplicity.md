# META
~~~sexpr
(snapshot (type semantic) (description "Requirement constraint members take a FeatureSpecializationPart in both forms, and a requirement body actor is the ActorUsage production with its extension keywords. SysML textual BNF RequirementConstraintUsage and ActorUsage; Pilot RequirementTest.sysml R2 and SemanticMetadata_valid.sysml r2."))
~~~
# SOURCE
~~~sysml
package RequirementBodyReferenceConstraintMultiplicity {
    requirement def R2 {
        assume c1[0..*];
        require c2[0..*];
        require c3 :> c2[1];
        require constraint c4 : C[1];
        actor #B a;
        actor b : B[0..2];
        assume #g constraint c5;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "requirement_body_reference_constraint_multiplicity.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sexpr
(stable-idempotent)
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 97) (line 3) (column 16) (len 2)) (segments (segment 0 (token "c1") (name "c1") (separator none) (span (offset 97) (line 3) (column 16) (len 2)))))
    (reference r1 (scope relative) (span (offset 123) (line 4) (column 17) (len 2)) (segments (segment 0 (token "c2") (name "c2") (separator none) (span (offset 123) (line 4) (column 17) (len 2)))))
    (reference r2 (scope relative) (span (offset 149) (line 5) (column 17) (len 2)) (segments (segment 0 (token "c3") (name "c3") (separator none) (span (offset 149) (line 5) (column 17) (len 2)))))
    (reference r3 (scope relative) (span (offset 155) (line 5) (column 23) (len 2)) (segments (segment 0 (token "c2") (name "c2") (separator none) (span (offset 155) (line 5) (column 23) (len 2)))))
    (reference r4 (scope relative) (span (offset 194) (line 6) (column 33) (len 1)) (segments (segment 0 (token "C") (name "C") (separator none) (span (offset 194) (line 6) (column 33) (len 1)))))
    (reference r5 (scope relative) (span (offset 215) (line 7) (column 16) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 215) (line 7) (column 16) (len 1)))))
    (reference r6 (scope relative) (span (offset 238) (line 8) (column 19) (len 1)) (segments (segment 0 (token "B") (name "B") (separator none) (span (offset 238) (line 8) (column 19) (len 1)))))
    (reference r7 (scope relative) (span (offset 263) (line 9) (column 17) (len 1)) (segments (segment 0 (token "g") (name "g") (separator none) (span (offset 263) (line 9) (column 17) (len 1)))))
  )
  (root (package (visibility none) (name "RequirementBodyReferenceConstraintMultiplicity") (body brace (requirement-def (name "R2") (modifiers) (body brace (require-constraint (kind assume) (constraint-keyword false) (name none) (target (ref r0)) (specializations) (multiplicity (lower (expression (span (offset 100) (line 3) (column 19) (len 1)) (integer 0))) (upper (expression (span (offset 103) (line 3) (column 22) (len 1)) (infinity)))) (value none) (body semicolon)) (require-constraint (kind require) (constraint-keyword false) (name none) (target (ref r1)) (specializations) (multiplicity (lower (expression (span (offset 126) (line 4) (column 20) (len 1)) (integer 0))) (upper (expression (span (offset 129) (line 4) (column 23) (len 1)) (infinity)))) (value none) (body semicolon)) (require-constraint (kind require) (constraint-keyword false) (name none) (target (ref r2)) (specializations (subsetting (relationship (kind subsets) (implied false) (targets (ref r3))) (value none))) (multiplicity (lower none) (upper (expression (span (offset 158) (line 5) (column 26) (len 1)) (integer 1)))) (value none) (body semicolon)) (require-constraint (kind require) (constraint-keyword true) (name "c4") (target none) (specializations (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4))))) (multiplicity (lower none) (upper (expression (span (offset 196) (line 6) (column 35) (len 1)) (integer 1)))) (value none) (body semicolon)) (actor (declaration (name "a") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (extensions (ref r5))) (actor (declaration (name "b") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity (lower (expression (span (offset 240) (line 8) (column 21) (len 1)) (integer 0))) (upper (expression (span (offset 243) (line 8) (column 24) (len 1)) (integer 2)))) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))) (require-constraint (kind assume) (constraint-keyword true) (name "c5") (target none) (specializations) (extensions (ref r7)) (value none) (body semicolon)))))))
)
~~~
