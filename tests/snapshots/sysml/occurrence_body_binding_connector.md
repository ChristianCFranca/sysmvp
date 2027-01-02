# META
~~~ini
description=An occurrence body admits NonOccurrenceUsageMember, whose elements include BindingConnectorAsUsage, so `bind a = b;` in an occurrence definition is a binding connector of that definition, lowered like one in a part body.
specification=OMG SysML 2.0 Language (formal/26-03-02), 8.2.2.9 Occurrences (OccurrenceBodyItem), 8.2.2.13.2 Binding Connectors (BindingConnectorAsUsage)
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
~~~
# SOURCE
~~~sysml
package OccurrenceBindings {
    occurrence def Forwarding {
        occurrence mq;
    }
    occurrence def Lifetime {
        ref part producer {
            event occurrence sent;
        }
        occurrence forw : Forwarding;
        bind producer.sent = forw.mq;
    }
}
~~~
# EXPECTED DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/occurrence_body_binding_connector.md"
    (diagnostics
    )
  )
)
~~~
# DIAGNOSTICS
~~~sexpr
(fixture-diagnostics
  (document "memory://snapshot/occurrence_body_binding_connector.md"
    (diagnostics
    )
  )
)
~~~
# SMG
~~~sexpr
(semantic-model
  (publication (phase resolved) (completeness complete) (has-evaluation true) (source-digest "blake3:4bb8d4a5176c3f1436c2d519506ed2ec95e3cc33e7d1be4f740f87c28abdb3cb") (admitted (standard-library 94)))
  (declarations
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings"))) (kind package) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq"))) (kind occurrence) (membership (kind feature) (visibility default)))
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime"))) (kind occurrence-def) (membership (kind owning) (visibility default)))
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (kind bind) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (bindSource (reference "producer::sent")) (bindTarget (reference "forw::mq")))))
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (kind occurrence) (membership (kind feature) (visibility default)) (authored (membership (kind feature) (visibility default)) (relationships (featureTyping (reference "Forwarding")))))
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer"))) (kind part) (membership (kind feature) (visibility default)) (facts (modifiers reference)))
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer::sent"))) (kind occurrence) (membership (kind feature) (visibility default)) (facts (modifiers event)))
  )
  (references
    (reference (id (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (kind bindSource) (ordinal 0))
      (authored-target "producer::sent")
      (outcome (status resolved) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer::sent")))))
    (reference (id (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (kind bindTarget) (ordinal 0))
      (authored-target "forw::mq")
      (outcome (status resolved) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq")))))
    (reference (id (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (kind featureTyping) (ordinal 0))
      (authored-target "Forwarding")
      (outcome (status resolved) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding")))))
  )
  (relationships
    (relationship (kind bindSource) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer::sent"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (kind bindSource) (ordinal 0)))
    (relationship (kind bindTarget) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (kind bindTarget) (ordinal 0)))
    (relationship (kind typing) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding"))) (provenance authored) (authored-reference (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (kind featureTyping) (ordinal 0)))
    (relationship (kind specialization) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq"))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind specialization) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (target (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::selfLinks"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer"))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer"))) (target (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))) (provenance implied))
    (relationship (kind typeFeaturing) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer::sent"))) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer"))) (provenance implied))
    (relationship (kind subsetting) (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer::sent"))) (target (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))) (provenance implied))
  )
  (evaluation
  )
)
~~~
# TYPES
~~~sexpr
(types
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
      (subtype (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw")) (scopes any))
    )
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq")))
      (featured-by (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime")))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any subclassification))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any subclassification))
    )
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0)))))
      (featured-by (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links"))))
      (effective-type (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::SelfLink")) (source inherited) (from (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::selfLinks"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::BinaryLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::Link")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::SelfLink")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::binaryLinks")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::links")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/links.md") (qualified-name "Links::selfLinks")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw")))
      (featured-by (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime")))
      (type (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding")) (provenance authored))
      (effective-type (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding")) (source direct))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence::suboccurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer")))
      (featured-by (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (source inherited) (from (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items"))))
      (effective-type (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (source inherited) (from (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (effective-type (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (source inherited) (from (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::Item")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/items.md") (qualified-name "Items::items")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::Object")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/objects.md") (qualified-name "Objects::objects")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::Part")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/parts.md") (qualified-name "Parts::parts")) (scopes any feature))
    )
    (declaration (id (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer::sent")))
      (featured-by (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer")))
      (effective-type (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (source inherited) (from (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things"))))
      (effective-type (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (source inherited) (from (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences"))))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::Anything")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/base.md") (qualified-name "Base::things")) (scopes any feature))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::Occurrence")) (scopes any))
      (supertype (node (document "memory://snapshot/sysml.library/occurrences.md") (qualified-name "Occurrences::occurrences")) (scopes any feature))
    )
)
~~~
# NAVIGATION
~~~sexpr
(navigation
  (query (document "memory://snapshot/occurrence_body_binding_connector.md") (range (start 9 13) (end 9 26)) (probe (position 9 13))
    (reference (id (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (kind bindSource) (ordinal 0) (authored-target "producer::sent")
      (outcome (status resolved) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::producer::sent")))))
    )
  )
  (query (document "memory://snapshot/occurrence_body_binding_connector.md") (range (start 9 29) (end 9 36)) (probe (position 9 29))
    (reference (id (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (path (named (kind package) (name "OccurrenceBindings")) (named (kind occurrence-def) (name "Lifetime")) (anonymous (kind bind) (ordinal 0))))) (kind bindTarget) (ordinal 0) (authored-target "forw::mq")
      (outcome (status resolved) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding::mq")))))
    )
  )
  (query (document "memory://snapshot/occurrence_body_binding_connector.md") (range (start 8 26) (end 8 36)) (probe (position 8 26))
    (reference (id (source (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Lifetime::forw"))) (kind featureTyping) (ordinal 0) (authored-target "Forwarding")
      (outcome (status resolved) (target (node (document "memory://snapshot/occurrence_body_binding_connector.md") (qualified-name "OccurrenceBindings::Forwarding")))))
    )
  )
)
~~~
