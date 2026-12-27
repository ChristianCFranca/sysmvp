# META
~~~ini
description=A connector end is resolved from the connector, so an interface end hides a feature the end inherits under the same name; a name that is no feature there is still unresolved
specification=KerML 1.0 (formal/2025-09-01), 8.2.3.5.2 Local and Global Namespaces: for a ReferenceSubsetting whose referencingFeature is an end feature of a connector, "the local Namespace is the owningNamespace of the Connector"
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    item def Fuel;
    port def FuelPort { out item fuel : Fuel; }
    interface def FuelLink {
        end port source : FuelPort;
        end port target : ~FuelPort;
        flow of Fuel from source.fuel to target.fuel;
    }
    interface def OtherNames {
        end port tank : FuelPort;
        end port engine : ~FuelPort;
        flow of Fuel from tank.fuel to engine.fuel;
    }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    item def Fuel;
    port def FuelPort { out item fuel : Fuel; }
    interface def FuelLink {
        end port source : FuelPort;
        end port target : ~FuelPort;
        flow of Fuel from source.oil to target.fuel;
    }
}
~~~
