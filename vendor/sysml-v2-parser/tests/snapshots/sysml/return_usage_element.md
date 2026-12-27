# META
~~~sexpr
(snapshot (type semantic) (description "A return parameter is any UsageElement, with its own keyword and prefixes (ReturnParameterMember, SysML 8.2.2.19)."))
~~~
# SOURCE
~~~sysml
package Valid {
    private import Definitions::*;
    private import ScalarValues::Real;
    calc def ReturnsCalc { return calc doubled : Double { in x = 2; } }
    calc def ReturnsAction { return action run : Run; }
    calc def ReturnsState { return state mode : Mode; }
    calc def ReturnsPart { return part pump : Pump; }
    calc def ReturnsReference { return ref part pump : Pump; }
    calc def ReturnsAbstract { return abstract part pump : Pump; }
    calc def ReturnsPort { return port outlet : Outlet; }
    calc def ReturnsRequirement { return requirement limit : Limit; }
    calc def ReturnsConstraint { return constraint bound { true } }
    calc def ReturnsOccurrence { return occurrence happening; }
    calc def ReturnsDerived { return derived attribute level : Real; }
    calc def ReturnsNumber { return level : Real; }
    analysis def Compare { subject pump : Pump; return calc doubled : Double { in x = 2; } }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "return_usage_element.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package Valid {
    private import Definitions::*;
    private import ScalarValues::Real;
    calc def ReturnsCalc {
        return calc doubled : Double {
            in x = 2;
        }
    }
    calc def ReturnsAction {
        return action run : Run;
    }
    calc def ReturnsState {
        return state mode : Mode;
    }
    calc def ReturnsPart {
        return part pump : Pump;
    }
    calc def ReturnsReference {
        return ref part pump : Pump;
    }
    calc def ReturnsAbstract {
        return abstract part pump : Pump;
    }
    calc def ReturnsPort {
        return port outlet : Outlet;
    }
    calc def ReturnsRequirement {
        return requirement limit : Limit;
    }
    calc def ReturnsConstraint {
        return constraint bound {
            true
        }
    }
    calc def ReturnsOccurrence {
        return occurrence happening;
    }
    calc def ReturnsDerived {
        return derived attribute level : Real;
    }
    calc def ReturnsNumber {
        return level : Real;
    }
    analysis def Compare {
        subject pump : Pump;
        return calc doubled : Double {
            in x = 2;
        }
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 35) (line 2) (column 20) (len 11)) (segments (segment 0 (token "Definitions") (name "Definitions") (separator none) (span (offset 35) (line 2) (column 20) (len 11)))))
    (reference r1 (scope relative) (span (offset 70) (line 3) (column 20) (len 18)) (segments (segment 0 (token "ScalarValues") (name "ScalarValues") (separator none) (span (offset 70) (line 3) (column 20) (len 12))) (segment 1 (token "Real") (name "Real") (separator colon-colon) (span (offset 84) (line 3) (column 34) (len 4)))))
    (reference r2 (scope relative) (span (offset 139) (line 4) (column 50) (len 6)) (segments (segment 0 (token "Double") (name "Double") (separator none) (span (offset 139) (line 4) (column 50) (len 6)))))
    (reference r3 (scope relative) (span (offset 211) (line 5) (column 50) (len 3)) (segments (segment 0 (token "Run") (name "Run") (separator none) (span (offset 211) (line 5) (column 50) (len 3)))))
    (reference r4 (scope relative) (span (offset 266) (line 6) (column 49) (len 4)) (segments (segment 0 (token "Mode") (name "Mode") (separator none) (span (offset 266) (line 6) (column 49) (len 4)))))
    (reference r5 (scope relative) (span (offset 383) (line 8) (column 56) (len 4)) (segments (segment 0 (token "Pump") (name "Pump") (separator none) (span (offset 383) (line 8) (column 56) (len 4)))))
    (reference r6 (scope relative) (span (offset 450) (line 9) (column 60) (len 4)) (segments (segment 0 (token "Pump") (name "Pump") (separator none) (span (offset 450) (line 9) (column 60) (len 4)))))
    (reference r7 (scope relative) (span (offset 506) (line 10) (column 49) (len 6)) (segments (segment 0 (token "Outlet") (name "Outlet") (separator none) (span (offset 506) (line 10) (column 49) (len 6)))))
    (reference r8 (scope relative) (span (offset 577) (line 11) (column 62) (len 5)) (segments (segment 0 (token "Limit") (name "Limit") (separator none) (span (offset 577) (line 11) (column 62) (len 5)))))
    (reference r9 (scope relative) (span (offset 883) (line 16) (column 43) (len 4)) (segments (segment 0 (token "Pump") (name "Pump") (separator none) (span (offset 883) (line 16) (column 43) (len 4)))))
    (reference r10 (scope relative) (span (offset 911) (line 16) (column 71) (len 6)) (segments (segment 0 (token "Double") (name "Double") (separator none) (span (offset 911) (line 16) (column 71) (len 6)))))
  )
  (root (package (visibility none) (name "Valid") (body brace (import (visibility private) (target (span (span (offset 35) (line 2) (column 20) (len 14))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 46) (line 2) (column 31) (len 3))) (separator (span (offset 46) (line 2) (column 31) (len 2))) (marker (span (offset 48) (line 2) (column 33) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 70) (line 3) (column 20) (len 18))) (all none) (ref r1) (shape (membership (recursive-suffix none)))) (body semicolon)) (calc-def (name "ReturnsCalc") (modifiers) (body brace (return-usage (calc-usage (name "doubled") (short-name none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body brace (in-out (direction in) (kind none) (reference false) (declaration "x") (short-name none) (subsets none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 155) (line 4) (column 66) (len 1)) (integer 2))))) (span (offset 148) (line 4) (column 59) (len 9)))))))) (calc-def (name "ReturnsAction") (modifiers) (body brace (return-usage (action-usage (keyword action) (name "run") (short-name none) (prefix (abstract false) (variation false) (reference false) (individual false)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon))))) (calc-def (name "ReturnsState") (modifiers) (body brace (return-usage (state-usage (name "mode") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon))))) (calc-def (name "ReturnsPart") (modifiers) (body brace (return-declaration (name "pump") (short-name none)))) (calc-def (name "ReturnsReference") (modifiers) (body brace (return-usage (part-usage (then false) (prefix (direction none) (derived false) (variance none) (constant false) (reference true) (individual false) (portion none) (extensions)) (declaration-name "pump") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (calc-def (name "ReturnsAbstract") (modifiers) (body brace (return-usage (part-usage (then false) (prefix (direction none) (derived false) (variance abstract) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "pump") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r6)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (calc-def (name "ReturnsPort") (modifiers) (body brace (return-usage (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "outlet") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon))))) (calc-def (name "ReturnsRequirement") (modifiers) (body brace (return-usage (requirement-usage (name "limit") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r8)))) (abstract false) (variation false) none (subsets none) (references none) (body semicolon))))) (calc-def (name "ReturnsConstraint") (modifiers) (body brace (return-usage (constraint-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "bound") (short-name none) (type none) (multiplicity none) (subsets none) (redefines none) (body brace (expression (span (offset 645) (line 12) (column 60) (len 4)) (boolean true))))))) (calc-def (name "ReturnsOccurrence") (modifiers) (body brace (return-usage (occurrence (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration "happening") (short-name none) (target none) (body semicolon))))) (calc-def (name "ReturnsDerived") (modifiers) (body brace (return-usage (attribute-usage)))) (calc-def (name "ReturnsNumber") (modifiers) (body brace (return-declaration (name "level") (short-name none)))) (analysis-case-def (name "Compare") (modifiers) (body brace (subject (name "pump") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r9)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (return-usage (calc-usage (name "doubled") (short-name none) (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r10)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (value none) (body brace (in-out (direction in) (kind none) (reference false) (declaration "x") (short-name none) (subsets none) (type none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 927) (line 16) (column 87) (len 1)) (integer 2))))) (span (offset 920) (line 16) (column 80) (len 9)))))))))))
)
~~~
