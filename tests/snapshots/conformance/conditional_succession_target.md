# META
~~~ini
description=After a guard, `then` and `else` name an action that exists; the form that declares the target belongs to a plain `then`
specification=OMG SysML 2.0 (formal/26-03-02), 8.2.2.17.8 Action Successions: GuardedTargetSuccession and DefaultTargetSuccession end in a TransitionSuccessionMember, whose ConnectorEnd is a reference
specification_url=https://www.omg.org/spec/SysML/2.0/Language/PDF
type=file
libraries=standard
diagnostic_messages=true
~~~
# SOURCE
## valid.sysml
~~~sysml
package Valid {
    private import ScalarValues::Boolean;
    action def Check { out isValid : Boolean; }
    action def CheckAndStore {
        first start;
        then action check : Check;
        then decide;
            if check.isValid then store;
            else done;
        action store;
        then done;
        if check.isValid { action log; }
    }
}
~~~
## invalid.sysml
~~~sysml
package Invalid {
    private import ScalarValues::Boolean;
    action def Check { out isValid : Boolean; }
    action def CheckAndStore {
        first start;
        then action check : Check;
        then decide;
            if check.isValid then action store;
    }
}
~~~
