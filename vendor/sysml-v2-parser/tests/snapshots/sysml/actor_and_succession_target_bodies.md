# META
~~~sexpr
(snapshot (type semantic) (description "An actor is a Usage with a body (SysML 8.2.2.21.1), and an ActionTargetSuccession ends in a UsageBody (SysML 8.2.2.17.8)."))
~~~
# SOURCE
~~~sysml
package Valid {
    private import Definitions::*;
    use case def Drive {
        subject car : Car;
        actor person : Driver {
            doc /* The one at the wheel. */
            attribute :>> licences = 1;
        }
        actor passenger : Driver = driver;
        actor guide { attribute name; }
        actor other : Driver;
    }
    requirement def Reach { subject car : Car; actor crew : Driver { doc /* The one who must reach the pedals. */ } }
}
package Successions {
    private import ScalarValues::Boolean;
    action def Deliver {
        in attribute isFull : Boolean;
        first start;
        then decide;
            if isFull then store { doc /* Only a full tank is stored. */ }
            else reject { doc /* The operator sees the alarm. */ }
        action store;
        then done { doc /* Nothing else to do. */ }
        action reject;
        first store if isFull then reject { doc /* A second look. */ }
        first reject then done;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "actor_and_succession_target_bodies.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package Valid {
    private import Definitions::*;
    use case def Drive {
        subject car : Car;
        actor person : Driver {
            doc
            /* The one at the wheel. */
            attribute :>> licences = 1;
        }
        actor passenger : Driver = driver;
        actor guide {
            attribute name;
        }
        actor other : Driver;
    }
    requirement def Reach {
        subject car : Car;
        actor crew : Driver {
            doc
            /* The one who must reach the pedals. */
        }
    }
}

package Successions {
    private import ScalarValues::Boolean;
    action def Deliver {
        in attribute isFull : Boolean;
        first start;
        then decide;
        if isFull then store {
            doc
            /* Only a full tank is stored. */
        } else reject {
            doc
            /* The operator sees the alarm. */
        }
        action store;
        then done {
            doc
            /* Nothing else to do. */
        }
        action reject;
        first store if isFull then reject {
            doc
            /* A second look. */
        }
        first reject then done;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 35) (line 2) (column 20) (len 11)) (segments (segment 0 (token "Definitions") (name "Definitions") (separator none) (span (offset 35) (line 2) (column 20) (len 11)))))
    (reference r1 (scope relative) (span (offset 98) (line 4) (column 23) (len 3)) (segments (segment 0 (token "Car") (name "Car") (separator none) (span (offset 98) (line 4) (column 23) (len 3)))))
    (reference r2 (scope relative) (span (offset 126) (line 5) (column 24) (len 6)) (segments (segment 0 (token "Driver") (name "Driver") (separator none) (span (offset 126) (line 5) (column 24) (len 6)))))
    (reference r3 (scope relative) (span (offset 205) (line 7) (column 27) (len 8)) (segments (segment 0 (token "licences") (name "licences") (separator none) (span (offset 205) (line 7) (column 27) (len 8)))))
    (reference r4 (scope relative) (span (offset 255) (line 9) (column 27) (len 6)) (segments (segment 0 (token "Driver") (name "Driver") (separator none) (span (offset 255) (line 9) (column 27) (len 6)))))
    (reference r5 (scope relative) (span (offset 264) (line 9) (column 36) (len 6)) (segments (segment 0 (token "driver") (name "driver") (separator none) (span (offset 264) (line 9) (column 36) (len 6)))))
    (reference r6 (scope relative) (span (offset 334) (line 11) (column 23) (len 6)) (segments (segment 0 (token "Driver") (name "Driver") (separator none) (span (offset 334) (line 11) (column 23) (len 6)))))
    (reference r7 (scope relative) (span (offset 390) (line 13) (column 43) (len 3)) (segments (segment 0 (token "Car") (name "Car") (separator none) (span (offset 390) (line 13) (column 43) (len 3)))))
    (reference r8 (scope relative) (span (offset 408) (line 13) (column 61) (len 6)) (segments (segment 0 (token "Driver") (name "Driver") (separator none) (span (offset 408) (line 13) (column 61) (len 6)))))
    (reference r9 (scope relative) (span (offset 509) (line 16) (column 20) (len 21)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 509) (line 16) (column 20) (len 12))) (segment 1 (token "Boolean") (name "Boolean") (separator colon-colon) (span (offset 523) (line 16) (column 34) (len 7)))))
    (reference r10 (scope relative) (span (offset 610) (line 19) (column 15) (len 5)) (segments (segment 0 (token "start") (name "start") (separator none) (span (offset 610) (line 19) (column 15) (len 5)))))
    (reference r11 (scope relative) (span (offset 653) (line 21) (column 16) (len 6)) (segments (segment 0 (token "isFull") (name "isFull") (separator none) (span (offset 653) (line 21) (column 16) (len 6)))))
    (reference r12 (scope relative) (span (offset 891) (line 26) (column 15) (len 5)) (segments (segment 0 (token "store") (name "store") (separator none) (span (offset 891) (line 26) (column 15) (len 5)))))
    (reference r13 (scope relative) (span (offset 900) (line 26) (column 24) (len 6)) (segments (segment 0 (token "isFull") (name "isFull") (separator none) (span (offset 900) (line 26) (column 24) (len 6)))))
    (reference r14 (scope relative) (span (offset 912) (line 26) (column 36) (len 6)) (segments (segment 0 (token "reject") (name "reject") (separator none) (span (offset 912) (line 26) (column 36) (len 6)))))
    (reference r15 (scope relative) (span (offset 962) (line 27) (column 15) (len 6)) (segments (segment 0 (token "reject") (name "reject") (separator none) (span (offset 962) (line 27) (column 15) (len 6)))))
    (reference r16 (scope relative) (span (offset 974) (line 27) (column 27) (len 4)) (segments (segment 0 (token "done") (name "done") (separator none) (span (offset 974) (line 27) (column 27) (len 4)))))
  )
  (root (package (visibility none) (name "Valid") (body brace (import (visibility private) (target (span (span (offset 35) (line 2) (column 20) (len 14))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 46) (line 2) (column 31) (len 3))) (separator (span (offset 46) (line 2) (column 31) (len 2))) (marker (span (offset 48) (line 2) (column 33) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (use-case-def (name "Drive") (modifiers) (body brace (subject (name "car") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r1)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (actor (declaration (name "person") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 153) (line 6) (column 19) (len 23)) (normalized "The one at the wheel. "))) (attribute-usage (declaration-name none) (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines (relationship (kind redefines) (implied false) (targets (ref r3)))) (references none) (crosses none) (intersects none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 216) (line 7) (column 38) (len 1)) (integer 1))))) (body semicolon)))) (actor (declaration (name "passenger") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 264) (line 9) (column 36) (len 6)) (ref r5)))))) (actor (declaration (name "guide") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (attribute-usage (declaration-name "name") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing none) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (actor (declaration (name "other") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))))) (requirement-def (name "Reach") (modifiers) (body brace (subject (name "car") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (actor (declaration (name "crew") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r8)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 423) (line 13) (column 76) (len 36)) (normalized "The one who must reach the pedals. "))))))))) (package (visibility none) (name "Successions") (body brace (import (visibility private) (target (span (span (offset 509) (line 16) (column 20) (len 21))) (all none) (ref r9) (shape (membership (recursive-suffix none)))) (body semicolon)) (action-def (name "Deliver") (modifiers) (specializes none) (body brace (attribute-usage) (first (source (expression (span (offset 610) (line 19) (column 15) (len 5)) (ref r10))) (target none) (body semicolon (span (span (offset 615) (line 19) (column 20) (len 1))))) (then-control (decide (prefix (direction none) (derived false) (variance none) (constant false) (individual false) (portion none) (extensions)) (declaration anonymous) (body semicolon (span (span (offset 636) (line 20) (column 20) (len 1)))))) (if (condition (expression (span (offset 653) (line 21) (column 16) (len 6)) (ref r11))) (then (body shorthand (then-action (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 679) (line 21) (column 42) (len 29)) (normalized "Only a full tank is stored. "))))))) (else (body shorthand (then-action (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 745) (line 22) (column 33) (len 30)) (normalized "The operator sees the alarm. ")))))))) (action-usage (keyword action) (name "store") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (then-action (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 828) (line 24) (column 27) (len 21)) (normalized "Nothing else to do. "))))) (action-usage (keyword action) (name "reject") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (guarded-succession (succession none) (first (ref r12)) (if (span (offset 897) (line 26) (column 21) (len 2))) (guard (expression (span (offset 900) (line 26) (column 24) (len 6)) (ref r13))) (then (span (offset 907) (line 26) (column 31) (len 4))) (target (connector-end (multiplicity none) (target (ref r14)))) (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 927) (line 26) (column 51) (len 16)) (normalized "A second look. "))))) (first (source (expression (span (offset 962) (line 27) (column 15) (len 6)) (ref r15))) (target (expression (span (offset 974) (line 27) (column 27) (len 4)) (ref r16))) (body semicolon (span (span (offset 978) (line 27) (column 31) (len 1))))))))))
)
~~~
