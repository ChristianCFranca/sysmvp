# META
~~~sexpr
(snapshot (type semantic) (description "Every requirement, case, state and calculation member starts with an optional visibility (MemberPrefix; SysML 8.2.2.18.1, 8.2.2.19, 8.2.2.21.1, 8.2.2.22, 8.2.2.24)."))
~~~
# SOURCE
~~~sysml
package Valid {
    private import Definitions::*;
    private import ScalarValues::Real;
    requirement def Limit {
        subject vehicle : Vehicle;
        protected actor driver : Person;
        private stakeholder owner : Person;
        public stakeholder operator : Person;
        private assume constraint { vehicle.speed > 0 }
        private require constraint { vehicle.ok }
        private require isReady;
        private frame safety;
        private frame concern noise : Safety;
    }
    requirement limit : Limit;
    ref shown = limit.operator;
    verification def BrakeTest {
        private subject vehicle : Vehicle;
        private objective { private verify fastBraking; }
    }
    use case def Drive {
        private subject vehicle : Vehicle;
        private actor driver : Person;
    }
    state def Modes {
        private entry action prepare : Prepare;
        protected do action run : Prepare;
        private exit;
        state ready;
    }
    calc def Twice {
        in x : Real;
        private return y : Real = 2 * x;
    }
    analysis def Compare {
        subject vehicle : Vehicle;
        private return result : Real = vehicle.speed;
    }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "member_prefix_of_role_members.md"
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
    requirement def Limit {
        subject vehicle : Vehicle;
        protected actor driver : Person;
        private stakeholder owner : Person;
        public stakeholder operator : Person;
        private assume constraint {
            vehicle.speed > 0
        }
        private require constraint {
            vehicle.ok
        }
        private require isReady;
        private frame safety;
        private frame concern noise : Safety;
    }
    requirement limit : Limit;
    ref shown = limit.operator;
    verification def BrakeTest {
        private subject vehicle : Vehicle;
        private objective {
            private verify fastBraking;
        }
    }
    use case def Drive {
        private subject vehicle : Vehicle;
        private actor driver : Person;
    }
    state def Modes {
        private entry action prepare : Prepare;
        protected do action run : Prepare;
        private exit;
        state ready;
    }
    calc def Twice {
        in x : Real;
        private return y : Real = 2 * x;
    }
    analysis def Compare {
        subject vehicle : Vehicle;
        private return result : Real = vehicle.speed;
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
    (reference r2 (scope relative) (span (offset 144) (line 5) (column 27) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 144) (line 5) (column 27) (len 7)))))
    (reference r3 (scope relative) (span (offset 186) (line 6) (column 34) (len 6)) (segments (segment 0 (token "Person") (name "Person") (separator none) (span (offset 186) (line 6) (column 34) (len 6)))))
    (reference r4 (scope relative) (span (offset 230) (line 7) (column 37) (len 6)) (segments (segment 0 (token "Person") (name "Person") (separator none) (span (offset 230) (line 7) (column 37) (len 6)))))
    (reference r5 (scope relative) (span (offset 276) (line 8) (column 39) (len 6)) (segments (segment 0 (token "Person") (name "Person") (separator none) (span (offset 276) (line 8) (column 39) (len 6)))))
    (reference r6 (scope relative) (span (offset 320) (line 9) (column 37) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 320) (line 9) (column 37) (len 7)))))
    (reference r7 (scope relative) (span (offset 328) (line 9) (column 45) (len 5)) (segments (segment 0 (token "speed") (name "speed") (separator none) (span (offset 328) (line 9) (column 45) (len 5)))))
    (reference r8 (scope relative) (span (offset 377) (line 10) (column 38) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 377) (line 10) (column 38) (len 7)))))
    (reference r9 (scope relative) (span (offset 385) (line 10) (column 46) (len 2)) (segments (segment 0 (token "ok") (name "ok") (separator none) (span (offset 385) (line 10) (column 46) (len 2)))))
    (reference r10 (scope relative) (span (offset 414) (line 11) (column 25) (len 7)) (segments (segment 0 (token "isReady") (name "isReady") (separator none) (span (offset 414) (line 11) (column 25) (len 7)))))
    (reference r11 (scope relative) (span (offset 445) (line 12) (column 23) (len 6)) (segments (segment 0 (token "safety") (name "safety") (separator none) (span (offset 445) (line 12) (column 23) (len 6)))))
    (reference r12 (scope relative) (span (offset 491) (line 13) (column 39) (len 6)) (segments (segment 0 (token "Safety") (name "Safety") (separator none) (span (offset 491) (line 13) (column 39) (len 6)))))
    (reference r13 (scope relative) (span (offset 529) (line 15) (column 25) (len 5)) (segments (segment 0 (token "Limit") (name "Limit") (separator none) (span (offset 529) (line 15) (column 25) (len 5)))))
    (reference r14 (scope relative) (span (offset 552) (line 16) (column 17) (len 5)) (segments (segment 0 (token "limit") (name "limit") (separator none) (span (offset 552) (line 16) (column 17) (len 5)))))
    (reference r15 (scope relative) (span (offset 558) (line 16) (column 23) (len 8)) (segments (segment 0 (token "operator") (name "operator") (separator none) (span (offset 558) (line 16) (column 23) (len 8)))))
    (reference r16 (scope relative) (span (offset 635) (line 18) (column 35) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 635) (line 18) (column 35) (len 7)))))
    (reference r17 (scope relative) (span (offset 687) (line 19) (column 44) (len 11)) (segments (segment 0 (token "fastBraking") (name "fastBraking") (separator none) (span (offset 687) (line 19) (column 44) (len 11)))))
    (reference r18 (scope relative) (span (offset 767) (line 22) (column 35) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 767) (line 22) (column 35) (len 7)))))
    (reference r19 (scope relative) (span (offset 807) (line 23) (column 32) (len 6)) (segments (segment 0 (token "Person") (name "Person") (separator none) (span (offset 807) (line 23) (column 32) (len 6)))))
    (reference r20 (scope relative) (span (offset 882) (line 26) (column 40) (len 7)) (segments (segment 0 (token "Prepare") (name "Prepare") (separator none) (span (offset 882) (line 26) (column 40) (len 7)))))
    (reference r21 (scope relative) (span (offset 925) (line 27) (column 35) (len 7)) (segments (segment 0 (token "Prepare") (name "Prepare") (separator none) (span (offset 925) (line 27) (column 35) (len 7)))))
    (reference r22 (scope relative) (span (offset 1019) (line 32) (column 16) (len 4)) (segments (segment 0 (token "Real") (name "Real") (separator none) (span (offset 1019) (line 32) (column 16) (len 4)))))
    (reference r23 (scope relative) (span (offset 1125) (line 36) (column 27) (len 7)) (segments (segment 0 (token "Vehicle") (name "Vehicle") (separator none) (span (offset 1125) (line 36) (column 27) (len 7)))))
    (reference r24 (scope relative) (span (offset 1166) (line 37) (column 33) (len 4)) (segments (segment 0 (token "Real") (name "Real") (separator none) (span (offset 1166) (line 37) (column 33) (len 4)))))
    (reference r25 (scope relative) (span (offset 1173) (line 37) (column 40) (len 7)) (segments (segment 0 (token "vehicle") (name "vehicle") (separator none) (span (offset 1173) (line 37) (column 40) (len 7)))))
    (reference r26 (scope relative) (span (offset 1181) (line 37) (column 48) (len 5)) (segments (segment 0 (token "speed") (name "speed") (separator none) (span (offset 1181) (line 37) (column 48) (len 5)))))
  )
  (root (package (visibility none) (name "Valid") (body brace (import (visibility private) (target (span (span (offset 35) (line 2) (column 20) (len 14))) (all none) (ref r0) (shape (namespace (wildcard-suffix (span (span (offset 46) (line 2) (column 31) (len 3))) (separator (span (offset 46) (line 2) (column 31) (len 2))) (marker (span (offset 48) (line 2) (column 33) (len 1)))) (recursive-suffix none) (combined-recursive-suffix-span none)))) (body semicolon)) (import (visibility private) (target (span (span (offset 70) (line 3) (column 20) (len 18))) (all none) (ref r1) (shape (membership (recursive-suffix none)))) (body semicolon)) (requirement-def (name "Limit") (modifiers) (body brace (subject (name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r2)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (actor (declaration (name "driver") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r3)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))) (stakeholder (visibility private (span (offset 202) (line 7) (column 9) (len 8))) (declaration (name "owner") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (target none)) (stakeholder (visibility public (span (offset 246) (line 8) (column 9) (len 7))) (declaration (name "operator") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r5)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (target none)) (require-constraint (visibility private (span (offset 292) (line 9) (column 9) (len 8))) (kind assume) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (expression (span (offset 320) (line 9) (column 37) (len 17)) (binary (operator ">") (left (expression (span (offset 320) (line 9) (column 37) (len 13)) (member-access (base (expression (span (offset 320) (line 9) (column 37) (len 7)) (ref r6))) (separator dot) (member (ref r7))))) (right (expression (span (offset 336) (line 9) (column 53) (len 1)) (integer 0))))))) (require-constraint (visibility private (span (offset 348) (line 10) (column 9) (len 8))) (kind require) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (expression (span (offset 377) (line 10) (column 38) (len 10)) (member-access (base (expression (span (offset 377) (line 10) (column 38) (len 7)) (ref r8))) (separator dot) (member (ref r9)))))) (require-constraint (visibility private (span (offset 398) (line 11) (column 9) (len 8))) (kind require) (constraint-keyword false) (name none) (target (ref r10)) (specializations) (value none) (body semicolon)) (frame (visibility private (span (offset 431) (line 12) (column 9) (len 8))) (concern-keyword false) (reference (ref r11)) (name none) (short-name none) (type none) (body semicolon)) (frame (visibility private (span (offset 461) (line 13) (column 9) (len 8))) (concern-keyword true) (reference none) (name "noise") (short-name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r12)))) (body semicolon)))) (requirement-usage (name "limit") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r13)))) (abstract false) (variation false) none (subsets none) (references none) (body semicolon)) (ref (name "shown") (short-name none) (prefix (direction none) (derived false) (usage-prefix none) (constant false)) (extensions) (kind none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 552) (line 16) (column 17) (len 14)) (member-access (base (expression (span (offset 552) (line 16) (column 17) (len 5)) (ref r14))) (separator dot) (member (ref r15))))))) (redefines none) (subsets none) (body semicolon)) (verification-case-def (name "BrakeTest") (modifiers) (body brace (subject (visibility private (span (offset 609) (line 18) (column 9) (len 8))) (name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r16)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (objective (visibility private) (name none) (type none) (body brace (verify (visibility private (span (offset 672) (line 19) (column 29) (len 8))) (explicit-requirement false) (requirement none) (target (ref r17)) (redefines none) (body semicolon)))))) (use-case-def (name "Drive") (modifiers) (body brace (subject (visibility private (span (offset 741) (line 22) (column 9) (len 8))) (name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r18)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (actor (declaration (name "driver") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r19)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none))))) (state-def (name "Modes") (modifiers) (body brace (entry (visibility private (span (offset 851) (line 26) (column 9) (len 8))) (action (action (name "prepare") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r20)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none)) (body semicolon)) (do (visibility protected (span (offset 899) (line 27) (column 9) (len 10))) (action (action (name "run") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r21)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none)) (body semicolon)) (exit (visibility private (span (offset 942) (line 28) (column 9) (len 8))) (action empty) (body semicolon)) (state-usage (name "ready") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (calc-def (name "Twice") (modifiers) (body brace (in-out (direction in) (kind none) (reference false) (declaration "x") (short-name none) (subsets none) (type (ref r22)) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (redefines none) (value none) (span (offset 1012) (line 32) (column 9) (len 12))) (return-declaration (visibility private (span (offset 1033) (line 33) (column 9) (len 8))) (name "y") (short-name none)))) (analysis-case-def (name "Compare") (modifiers) (body brace (subject (name "vehicle") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r23)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (case-return (visibility private (span (offset 1142) (line 37) (column 9) (len 8))) (declaration "result") (target none) (type (ref r24)) (redefines none) (feature-kind none) (subsetting false) (value (feature-value (kind bind) (default false) (expression (expression (span (offset 1173) (line 37) (column 40) (len 13)) (member-access (base (expression (span (offset 1173) (line 37) (column 40) (len 7)) (ref r25))) (separator dot) (member (ref r26)))))))))))))
)
~~~
