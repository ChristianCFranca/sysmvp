# META
~~~sexpr
(snapshot (type semantic) (description "SuccessionFlowUsage is a StructureUsageElement, so a package owns it directly, with a prefix, a declaration and a payload, beside a SuccessionAsUsage that starts with the same keyword."))
~~~
# SOURCE
~~~sysml
package P {
    succession flow a.x to b.y;
    succession flow from a.x to b.y;
    private succession flow move : Move of Fuel from a.x to b.y { doc /* moved */ }
    succession flow later;
    succession order first a then b;
    first a then b;
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "package_succession_flow.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package P {
    succession flow from a.x to b.y;
    succession flow from a.x to b.y;
    private succession flow move : Move of Fuel from a.x to b.y {
        doc
        /* moved */
    }
    succession flow later;
    succession order first a then b;
    first a then b;
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 32) (line 2) (column 21) (len 3)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 32) (line 2) (column 21) (len 1))) (segment 1 (token "x") (name "x") (separator dot) (span (offset 34) (line 2) (column 23) (len 1)))))
    (reference r1 (scope relative) (span (offset 39) (line 2) (column 28) (len 3)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 39) (line 2) (column 28) (len 1))) (segment 1 (token "y") (name "y") (separator dot) (span (offset 41) (line 2) (column 30) (len 1)))))
    (reference r2 (scope relative) (span (offset 69) (line 3) (column 26) (len 3)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 69) (line 3) (column 26) (len 1))) (segment 1 (token "x") (name "x") (separator dot) (span (offset 71) (line 3) (column 28) (len 1)))))
    (reference r3 (scope relative) (span (offset 76) (line 3) (column 33) (len 3)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 76) (line 3) (column 33) (len 1))) (segment 1 (token "y") (name "y") (separator dot) (span (offset 78) (line 3) (column 35) (len 1)))))
    (reference r4 (scope relative) (span (offset 116) (line 4) (column 36) (len 4)) (segments (segment 0 (token "Move") (name "Move") (separator none) (span (offset 116) (line 4) (column 36) (len 4)))))
    (reference r5 (scope relative) (span (offset 124) (line 4) (column 44) (len 4)) (segments (segment 0 (token "Fuel") (name "Fuel") (separator none) (span (offset 124) (line 4) (column 44) (len 4)))))
    (reference r6 (scope relative) (span (offset 134) (line 4) (column 54) (len 3)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 134) (line 4) (column 54) (len 1))) (segment 1 (token "x") (name "x") (separator dot) (span (offset 136) (line 4) (column 56) (len 1)))))
    (reference r7 (scope relative) (span (offset 141) (line 4) (column 61) (len 3)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 141) (line 4) (column 61) (len 1))) (segment 1 (token "y") (name "y") (separator dot) (span (offset 143) (line 4) (column 63) (len 1)))))
    (reference r8 (scope relative) (span (offset 219) (line 6) (column 28) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 219) (line 6) (column 28) (len 1)))))
    (reference r9 (scope relative) (span (offset 226) (line 6) (column 35) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 226) (line 6) (column 35) (len 1)))))
    (reference r10 (scope relative) (span (offset 239) (line 7) (column 11) (len 1)) (segments (segment 0 (token "a") (name "a") (separator none) (span (offset 239) (line 7) (column 11) (len 1)))))
    (reference r11 (scope relative) (span (offset 246) (line 7) (column 18) (len 1)) (segments (segment 0 (token "b") (name "b") (separator none) (span (offset 246) (line 7) (column 18) (len 1)))))
  )
  (root (package (visibility none) (name "P") (body brace (flow-usage (kind succession-flow) (visibility none) (declaration (endpoint-only (from (connector-end (multiplicity none) (target (ref r0)))) (to (connector-end (multiplicity none) (target (ref r1)))))) (body (body semicolon))) (flow-usage (kind succession-flow) (visibility none) (declaration (endpoint-only (from (connector-end (multiplicity none) (target (ref r2)))) (to (connector-end (multiplicity none) (target (ref r3)))))) (body (body semicolon))) (flow-usage (kind succession-flow) (visibility private) (declaration (declared (name "move") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r4)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (payloads (payload (of (span (offset 121) (line 4) (column 41) (len 2))) (feature (name none) (type (ref r5)) (conjugated false) (multiplicity none)))) (endpoints (from (connector-end (multiplicity none) (target (ref r6)))) (to (connector-end (multiplicity none) (target (ref r7))))))) (body (body brace (doc (name none) (short-name none) (locale none) (body (span (offset 153) (line 4) (column 73) (len 7)) (normalized "moved ")))))) (flow-usage (kind succession-flow) (visibility none) (declaration (declared (name "later") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none)) (value none) (payloads) (endpoints none))) (body (body semicolon))) (first (source (expression (span (offset 219) (line 6) (column 28) (len 1)) (ref r8))) (target (expression (span (offset 226) (line 6) (column 35) (len 1)) (ref r9))) (body semicolon (span (span (offset 227) (line 6) (column 36) (len 1))))) (first (source (expression (span (offset 239) (line 7) (column 11) (len 1)) (ref r10))) (target (expression (span (offset 246) (line 7) (column 18) (len 1)) (ref r11))) (body semicolon (span (span (offset 247) (line 7) (column 19) (len 1))))))))
)
~~~
