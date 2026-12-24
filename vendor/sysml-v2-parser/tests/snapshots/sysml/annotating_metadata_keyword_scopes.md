# META
~~~sexpr
(snapshot (type semantic) (description "The `metadata` spelling of MetadataUsage in the bodies that dispatch it as an AnnotatingElement, with valid siblings around it."))
~~~
# SOURCE
~~~sysml
package MetadataKeywordScopes {
    metadata def Tag;
    part def Subject;
    attribute def Amount;
    requirement def Need;
    port def Plug;
    requirement def InRequirementDef {
        attribute earlier : Amount;
        metadata Tag;
        metadata named : Tag;
        metadata Tag about Subject;
        require constraint { metadata Tag; true }
        attribute later : Amount;
    }
    concern def InConcernDef { metadata Tag; }
    viewpoint def InViewpointDef { metadata Tag; }
    use case def InUseCaseDef {
        subject earlier : Subject { metadata Tag; }
        metadata Tag;
        objective { metadata Tag; }
        attribute later : Amount;
    }
    case def InCaseDef { metadata Tag; }
    analysis def InAnalysisDef { metadata Tag; }
    verification def InVerificationDef {
        subject s : Subject;
        metadata Tag;
        objective { verify requirement : Need { metadata Tag; } }
    }
    state def InStateDef {
        state earlier;
        metadata Tag;
        state later;
    }
    port def InPortDef {
        attribute earlier : Amount;
        metadata Tag;
        attribute later : Amount;
    }
    port inPort : Plug { metadata Tag; }
    occurrence def InOccurrenceDef { metadata Tag; }
    connection def InConnectionDef { end part a : Subject; end part b : Subject; metadata Tag; }
    interface def InInterfaceDef { end port a : Plug; end port b : Plug; metadata Tag; }
    constraint def InConstraintDef { metadata Tag; true }
    enum def InEnumDef {
        metadata Tag;
        enum later;
    }
    rendering def InRenderingDef { metadata Tag; }
    dependency from Subject to Need { metadata Tag; }
}
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "annotating_metadata_keyword_scopes.md"
    (diagnostics
    )
  )
)
~~~
# FORMAT
~~~sysml
package MetadataKeywordScopes {
    metadata def Tag;
    part def Subject;
    attribute def Amount;
    requirement def Need;
    port def Plug;
    requirement def InRequirementDef {
        attribute earlier : Amount;
        metadata Tag;
        metadata named : Tag;
        metadata Tag about Subject;
        require constraint {
            metadata Tag;
            true
        }
        attribute later : Amount;
    }
    concern def InConcernDef {
        metadata Tag;
    }
    viewpoint def InViewpointDef {
        metadata Tag;
    }
    use case def InUseCaseDef {
        subject earlier : Subject {
            metadata Tag;
        }
        metadata Tag;
        objective {
            metadata Tag;
        }
        attribute later : Amount;
    }
    case def InCaseDef {
        metadata Tag;
    }
    analysis def InAnalysisDef {
        metadata Tag;
    }
    verification def InVerificationDef {
        subject s : Subject;
        metadata Tag;
        objective {
            verify requirement  : Need {
                metadata Tag;
            }
        }
    }
    state def InStateDef {
        state earlier;
        metadata Tag;
        state later;
    }
    port def InPortDef {
        attribute earlier : Amount;
        metadata Tag;
        attribute later : Amount;
    }
    port inPort : Plug {
        metadata Tag;
    }
    occurrence def InOccurrenceDef {
        metadata Tag;
    }
    connection def InConnectionDef {
        end part a : Subject;
        end part b : Subject;
        metadata Tag;
    }
    interface def InInterfaceDef {
        end port a : Plug;
        end port b : Plug;
        metadata Tag;
    }
    constraint def InConstraintDef {
        metadata Tag;
        true
    }
    enum def InEnumDef {
        metadata Tag;
        enum later;
    }
    rendering def InRenderingDef {
        metadata Tag;
    }
    dependency from Subject to Need {
        metadata Tag;
    }
}
~~~
# AST
~~~sexpr
(parsed-document
  (name-language sysml)
  (references
    (reference r0 (scope relative) (span (offset 239) (line 9) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 239) (line 9) (column 18) (len 3)))))
    (reference r1 (scope relative) (span (offset 269) (line 10) (column 26) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 269) (line 10) (column 26) (len 3)))))
    (reference r2 (scope relative) (span (offset 291) (line 11) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 291) (line 11) (column 18) (len 3)))))
    (reference r3 (scope relative) (span (offset 301) (line 11) (column 28) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 301) (line 11) (column 28) (len 7)))))
    (reference r4 (scope relative) (span (offset 348) (line 12) (column 39) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 348) (line 12) (column 39) (len 3)))))
    (reference r5 (scope relative) (span (offset 440) (line 15) (column 41) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 440) (line 15) (column 41) (len 3)))))
    (reference r6 (scope relative) (span (offset 491) (line 16) (column 45) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 491) (line 16) (column 45) (len 3)))))
    (reference r7 (scope relative) (span (offset 556) (line 18) (column 27) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 556) (line 18) (column 27) (len 7)))))
    (reference r8 (scope relative) (span (offset 575) (line 18) (column 46) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 575) (line 18) (column 46) (len 3)))))
    (reference r9 (scope relative) (span (offset 599) (line 19) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 599) (line 19) (column 18) (len 3)))))
    (reference r10 (scope relative) (span (offset 633) (line 20) (column 30) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 633) (line 20) (column 30) (len 3)))))
    (reference r11 (scope relative) (span (offset 714) (line 23) (column 35) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 714) (line 23) (column 35) (len 3)))))
    (reference r12 (scope relative) (span (offset 763) (line 24) (column 43) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 763) (line 24) (column 43) (len 3)))))
    (reference r13 (scope relative) (span (offset 831) (line 26) (column 21) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 831) (line 26) (column 21) (len 7)))))
    (reference r14 (scope relative) (span (offset 857) (line 27) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 857) (line 27) (column 18) (len 3)))))
    (reference r15 (scope relative) (span (offset 903) (line 28) (column 42) (len 4)) (segments (segment 0 (token "Need") (name "Need") (separator none) (span (offset 903) (line 28) (column 42) (len 4)))))
    (reference r16 (scope relative) (span (offset 919) (line 28) (column 58) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 919) (line 28) (column 58) (len 3)))))
    (reference r17 (scope relative) (span (offset 1001) (line 32) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1001) (line 32) (column 18) (len 3)))))
    (reference r18 (scope relative) (span (offset 1086) (line 36) (column 29) (len 6)) (segments (segment 0 (token "Amount") (name "Amount") (separator none) (span (offset 1086) (line 36) (column 29) (len 6)))))
    (reference r19 (scope relative) (span (offset 1111) (line 37) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1111) (line 37) (column 18) (len 3)))))
    (reference r20 (scope relative) (span (offset 1142) (line 38) (column 27) (len 6)) (segments (segment 0 (token "Amount") (name "Amount") (separator none) (span (offset 1142) (line 38) (column 27) (len 6)))))
    (reference r21 (scope relative) (span (offset 1174) (line 40) (column 19) (len 4)) (segments (segment 0 (token "Plug") (name "Plug") (separator none) (span (offset 1174) (line 40) (column 19) (len 4)))))
    (reference r22 (scope relative) (span (offset 1190) (line 40) (column 35) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1190) (line 40) (column 35) (len 3)))))
    (reference r23 (scope relative) (span (offset 1243) (line 41) (column 47) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1243) (line 41) (column 47) (len 3)))))
    (reference r24 (scope relative) (span (offset 1300) (line 42) (column 51) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 1300) (line 42) (column 51) (len 7)))))
    (reference r25 (scope relative) (span (offset 1322) (line 42) (column 73) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 1322) (line 42) (column 73) (len 7)))))
    (reference r26 (scope relative) (span (offset 1340) (line 42) (column 91) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1340) (line 42) (column 91) (len 3)))))
    (reference r27 (scope relative) (span (offset 1395) (line 43) (column 49) (len 4)) (segments (segment 0 (token "Plug") (name "Plug") (separator none) (span (offset 1395) (line 43) (column 49) (len 4)))))
    (reference r28 (scope relative) (span (offset 1414) (line 43) (column 68) (len 4)) (segments (segment 0 (token "Plug") (name "Plug") (separator none) (span (offset 1414) (line 43) (column 68) (len 4)))))
    (reference r29 (scope relative) (span (offset 1429) (line 43) (column 83) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1429) (line 43) (column 83) (len 3)))))
    (reference r30 (scope relative) (span (offset 1482) (line 44) (column 47) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1482) (line 44) (column 47) (len 3)))))
    (reference r31 (scope relative) (span (offset 1536) (line 46) (column 18) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1536) (line 46) (column 18) (len 3)))))
    (reference r32 (scope relative) (span (offset 1611) (line 49) (column 45) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1611) (line 49) (column 45) (len 3)))))
    (reference r33 (scope relative) (span (offset 1638) (line 50) (column 21) (len 7)) (segments (segment 0 (token "Subject") (name "Subject") (separator none) (span (offset 1638) (line 50) (column 21) (len 7)))))
    (reference r34 (scope relative) (span (offset 1649) (line 50) (column 32) (len 4)) (segments (segment 0 (token "Need") (name "Need") (separator none) (span (offset 1649) (line 50) (column 32) (len 4)))))
    (reference r35 (scope relative) (span (offset 1665) (line 50) (column 48) (len 3)) (segments (segment 0 (token "Tag") (name "Tag") (separator none) (span (offset 1665) (line 50) (column 48) (len 3)))))
  )
  (root (package (visibility none) (name "MetadataKeywordScopes") (body brace (metadata-def (name "Tag") (abstract false) (specializes none) (body semicolon)) (part-def (name "Subject") (modifiers) (body semicolon)) (attribute-def (declaration-name "Amount") (short-name none) (modifiers) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (value none) (body semicolon)) (requirement-def (name "Need") (modifiers) (body semicolon)) (port-def (name "Plug") (modifiers) (specializes none) (body semicolon)) (requirement-def (name "InRequirementDef") (modifiers) (body brace (attribute-usage) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r0)) (about) (body semicolon)) (metadata-annotation (prefixes) (introducer metadata) (declared-name (name "named") (short-name none) (typed-by colon)) (type (ref r1)) (about) (body semicolon)) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r2)) (about (ref r3)) (body semicolon)) (require-constraint (kind require) (constraint-keyword true) (name none) (target none) (specializations) (value none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r4)) (about) (body semicolon)) (expression (span (offset 353) (line 12) (column 44) (len 4)) (boolean true)))) (attribute-usage))) (concern-usage (name "InConcernDef") (short-name none) (visibility none) (abstract false) (individual false) (definition true) (type none) (multiplicity none) (subsets none) (redefines none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r5)) (about) (body semicolon)))) (viewpoint-def (name "InViewpointDef") (short-name none) (modifiers) (specializes none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r6)) (about) (body semicolon)))) (use-case-def (name "InUseCaseDef") (modifiers) (body brace (subject (name "earlier") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r7)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r8)) (about) (body semicolon)))) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r9)) (about) (body semicolon)) (objective (visibility none) (name none) (type none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r10)) (about) (body semicolon)))) (attribute-usage))) (case-def (name "InCaseDef") (modifiers) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r11)) (about) (body semicolon)))) (analysis-case-def (name "InAnalysisDef") (modifiers) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r12)) (about) (body semicolon)))) (verification-case-def (name "InVerificationDef") (modifiers) (body brace (subject (name "s") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r13)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r14)) (about) (body semicolon)) (objective (visibility none) (name none) (type none) (body brace (verify (explicit-requirement true) (requirement (name none) (type (typing (kind typing) (conjugated false) (implied false) (targets (ref r15)))) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r16)) (about) (body semicolon)))) (target none) (redefines none)))))) (state-def (name "InStateDef") (modifiers) (body brace (state-usage (name "earlier") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r17)) (about) (body semicolon)) (state-usage (name "later") (short-name none) (prefix (direction none) (derived false) (abstract false) (reference false) (individual false)) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (body semicolon)))) (port-def (name "InPortDef") (modifiers) (specializes none) (body brace (attribute-usage (declaration-name "earlier") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r18)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r19)) (about) (body semicolon)) (attribute-usage (declaration-name "later") (direction none) (derived false) (usage-prefix none) (constant false) (reference false) (end false) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r20)))) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)))) (port-usage (prefix (direction none) (derived false) (variance none) (constant false) (reference false) (individual false) (portion none) (extensions)) (declaration-name "inPort") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r21)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r22)) (about) (body semicolon)))) (occurrence-def (name "InOccurrenceDef") (short-name none) (modifiers) (specializes none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r23)) (about) (body semicolon)))) (connection-def (name "InConnectionDef") (modifiers) (extensions) (specializes none) (body brace (part-usage (then false) (prefix (end (cross none)) (extensions)) (declaration-name "a") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r24)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (part-usage (then false) (prefix (end (cross none)) (extensions)) (declaration-name "b") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r25)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r26)) (about) (body semicolon)))) (interface-def (name "InInterfaceDef") (modifiers) (specializes none) (body brace (port-usage (prefix (end (cross none)) (extensions)) (declaration-name "a") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r27)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (port-usage (prefix (end (cross none)) (extensions)) (declaration-name "b") (short-name none) (typing (typing (kind typing) (conjugated false) (implied false) (targets (ref r28)))) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon)) (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r29)) (about) (body semicolon)))) (constraint-def (name "InConstraintDef") (modifiers) (specializes none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r30)) (about) (body semicolon)) (expression (span (offset 1487) (line 44) (column 52) (len 4)) (boolean true)))) (enum-def (name "InEnumDef") (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r31)) (about) (body semicolon)) (enum-value (extensions) (enum-keyword present) (visibility none) (name "later") (short-name none) (typing none) (multiplicity none) (multiplicity-modifiers (ordering none) (uniqueness none)) (subsets none) (redefines none) (references none) (crosses none) (intersects none) (value none) (body semicolon) (span (offset 1549) (line 47) (column 9) (len 11))))) (rendering-def (name "InRenderingDef") (short-name none) (modifiers) (specializes none) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r32)) (about) (body semicolon)))) (dependency (clients (ref r33)) (suppliers (ref r34)) (body brace (metadata-annotation (prefixes) (introducer metadata) (declared-name none) (type (ref r35)) (about) (body semicolon)))))))
)
~~~
