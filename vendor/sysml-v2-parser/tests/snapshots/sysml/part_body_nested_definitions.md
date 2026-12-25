# META
~~~sexpr
(snapshot (type semantic) (description "UsageBody = DefinitionBody, so a part usage body owns every DefinitionElement a part definition body does: AttributeDefinition, InterfaceDefinition and IndividualDefinition beside their usages. IndividualDefinition is also admitted in the part definition body."))
~~~
# SOURCE
~~~sysml
package P {
    part def Car {
        individual def Prototype;
        abstract individual def Series :> Prototype { attribute serial; }
        individual prototype : Prototype;
    }
    part car : Car {
        attribute def Trim;
        private abstract attribute def Finish :> Trim { attribute gloss; }
        attribute trim : Trim;
        attribute :>> mass = 3;
        interface def Hitch;
        interface def Plug { end a; end b; }
        interface hitch : Hitch;
        individual def Mine;
        individual mine : Mine;
        occurrence trip;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "part_body_nested_definitions.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package P {
    part def Car {
        individual def Prototype;
        abstract individual def Series :> Prototype {
            attribute serial;
        }
        individual prototype : Prototype;
    }
    part car : Car {
        attribute def Trim;
        private abstract attribute def Finish :> Trim {
            attribute gloss;
        }
        attribute trim : Trim;
        attribute :>> mass = 3;
        interface def Hitch;
        interface def Plug {
            end a;
            end b;
        }
        interface hitch : Hitch;
        individual def Mine;
        individual mine : Mine;
        occurrence trip;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 170) (line 5) (column 32) (len 9)) (segments (segment 0 (token "Prototype") (name "Prototype") (separator none) (span (offset 170) (line 5) (column 32) (len 9)))))
    (reference r1 (scope relative) (span (offset 202) (line 7) (column 16) (len 3)) (segments (segment 0 (token "Car") (name "Car") (separator none) (span (offset 202) (line 7) (column 16) (len 3)))))
    (reference r2 (scope relative) (span (offset 285) (line 9) (column 50) (len 4)) (segments (segment 0 (token "Trim") (name "Trim") (separator none) (span (offset 285) (line 9) (column 50) (len 4)))))
    (reference r3 (scope relative) (span (offset 336) (line 10) (column 26) (len 4)) (segments (segment 0 (token "Trim") (name "Trim") (separator none) (span (offset 336) (line 10) (column 26) (len 4)))))
    (reference r4 (scope relative) (span (offset 364) (line 11) (column 23) (len 4)) (segments (segment 0 (token "mass") (name "mass") (separator none) (span (offset 364) (line 11) (column 23) (len 4)))))
    (reference r5 (scope relative) (span (offset 474) (line 14) (column 27) (len 5)) (segments (segment 0 (token "Hitch") (name "Hitch") (separator none) (span (offset 474) (line 14) (column 27) (len 5)))))
    (reference r6 (scope relative) (span (offset 536) (line 16) (column 27) (len 4)) (segments (segment 0 (token "Mine") (name "Mine") (separator none) (span (offset 536) (line 16) (column 27) (len 4)))))
  )
  (root (package (visibility none) (name "P") (body brace (part-def (name "Car") (modifiers) (body brace (individual-def (modifiers)) (individual-def (modifiers (abstract (span (offset 73) (line 4) (column 9) (len 8))))) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual true) (portion none) (extensions)) (declaration "prototype") (short-name none) (target none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r0)))) (body semicolon)))) (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "car") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (attribute-def (declaration-name "Trim") (short-name none) (modifiers) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (body semicolon)) (attribute-def (declaration-name "Finish") (short-name none) (modifiers (abstract (span (offset 252) (line 9) (column 17) (len 8)))) (typing (typing (kind subclassification) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (body brace (attribute-usage (declaration-name "gloss") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (attribute-usage (declaration-name "trim") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r4)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 371) (line 11) (column 30) (len 1)) (integer 3))))) (body semicolon)) (interface-def (name "Hitch") (modifiers) (specializes none) (body semicolon)) (interface-def (name "Plug") (modifiers) (specializes none) (body brace (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer bare) (extensions) (short-name none) (identity (declaration (name "a") (span (offset 436) (line 13) (column 34) (len 1)))) (typing none) (references none) (multiplicity none) (redefines none) (crosses none)) (end (prefix (direction none) (derived false) (constant false) (variance none)) (introducer bare) (extensions) (short-name none) (identity (declaration (name "b") (span (offset 443) (line 13) (column 41) (len 1)))) (typing none) (references none) (multiplicity none) (redefines none) (crosses none)))) (interface-usage (form declaration) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (name "hitch") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (part none) (body semicolon)) (individual-def (modifiers)) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual true) (portion none) (extensions)) (declaration "mine") (short-name none) (target none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (body semicolon)) (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "trip") (short-name none) (target none) (body semicolon)))))))
)
~~~
