# META
~~~sexpr
(snapshot (type recovery) (description "`then` and the `else` of an IfNode take an action, never a conditional succession; each mistake is one error and the later members stay (SysML 8.2.2.17.1, 8.2.2.17.7)."))
~~~
# SOURCE
~~~sysml
package Invalid {
    private import ScalarValues::Boolean;
    action def Deliver {
        in attribute isFull : Boolean;
        action measure;
        then if isFull then store;
        action store;
        then if isFull then reject; else store;
        action reject;
        then if isFull { action log; } else if isFull then store;
    }
    action deliver {
        in attribute isFull : Boolean;
        action measure;
        then if isFull then store;
        action store;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "if_action_without_body_recovery.md"
    (diagnostics
      (diagnostic (code "if_action_without_body") (severity error) (category parseerror) (span (offset 161) (line 6) (column 14) (len 2)) (message "`then` takes an action, and `if ... then ...;` is a conditional succession, not an action"))
      (diagnostic (code "if_action_without_body") (severity error) (category parseerror) (span (offset 218) (line 8) (column 14) (len 2)) (message "`then` takes an action, and `if ... then ...;` is a conditional succession, not an action"))
      (diagnostic (code "if_action_without_body") (severity error) (category parseerror) (span (offset 320) (line 10) (column 45) (len 2)) (message "`else` does not take the conditional succession `if ... then ...;`"))
      (diagnostic (code "if_action_without_body") (severity error) (category parseerror) (span (offset 445) (line 15) (column 14) (len 2)) (message "`then` takes an action, and `if ... then ...;` is a conditional succession, not an action"))
    )
  )
)
~~~
# FORMAT
~~~sysml
package Invalid {
    private import ScalarValues::Boolean;
    action def Deliver {
        in attribute isFull : Boolean;
        action measure;
        then if isFull then store;
        action store;
        then if isFull then reject; else store;
        action reject;
        then if isFull {
            action log;
        }
        else if isFull then store;
    }
    action deliver {
        in attribute isFull : Boolean;
        action measure;
        then if isFull then store;
        action store;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 37) (line 2) (column 20) (len 21)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 37) (line 2) (column 20) (len 12))) (segment 1 (token "Boolean") (name "Boolean") (separator colon-colon) (span (offset 51) (line 2) (column 34) (len 7)))))
    (reference r1 (scope relative) (span (offset 292) (line 10) (column 17) (len 6)) (segments (segment 0 (token "isFull") (name "isFull") (separator none) (span (offset 292) (line 10) (column 17) (len 6)))))
    (reference r2 (scope relative) (span (offset 399) (line 13) (column 31) (len 7)) (segments (segment 0 (token "Boolean") (name "Boolean") (separator none) (span (offset 399) (line 13) (column 31) (len 7)))))
  )
  (root (package (visibility none) (name "Invalid") (body brace (import (visibility private) (target (span (span (offset 37) (line 2) (column 20) (len 21))) (all none) (ref r0) (shape (membership (recursive-suffix none)))) (body semicolon)) (action-def (name "Deliver") (modifiers) (specializes none) (body brace (attribute-usage) (action-usage (keyword action) (name "measure") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "if_action_without_body") (found "then") (span (offset 156) (line 6) (column 9) (len 35)) (diagnostic-span (span (offset 161) (line 6) (column 14) (len 2)))) (action-usage (keyword action) (name "store") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "if_action_without_body") (found "then") (span (offset 213) (line 8) (column 9) (len 48)) (diagnostic-span (span (offset 218) (line 8) (column 14) (len 2)))) (action-usage (keyword action) (name "reject") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (then-if (if (condition (expression (span (offset 292) (line 10) (column 17) (len 6)) (ref r1))) (then (body brace (action-usage (keyword action) (name "log") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (else none))) (malformed (code "if_action_without_body") (found "then") (span (offset 315) (line 10) (column 40) (len 31)) (diagnostic-span (span (offset 320) (line 10) (column 45) (len 2)))))) (action-usage (keyword action) (name "deliver") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body brace (attribute-usage (declaration-name "isFull") (direction in) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (action-usage (keyword action) (name "measure") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (malformed (code "if_action_without_body") (found "then") (span (offset 440) (line 15) (column 9) (len 35)) (diagnostic-span (span (offset 445) (line 15) (column 14) (len 2)))) (action-usage (keyword action) (name "store") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))))))
)
~~~
