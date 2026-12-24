// Satisfy claims whose verdict the model's own values decide (SysML v2 7.21.4): one that holds, one
// that the values contradict, one that lacks a value and one whose requirement is only in words.
package DroneVerdicts {
    private import ISQ::mass;
    private import SI::*;
    private import StandardViewDefinitions::*;

    package Design {
        part def Drone {
            attribute mass :> ISQ::mass;
        }
        part light : Drone {
            attribute redefines mass = 9500 [g];
        }
        part heavy : Drone {
            attribute redefines mass = 12 [kg];
        }
        part sketch : Drone;
    }

    package Requirements {
        private import Design::Drone;

        requirement <'SYS-01'> maxMass {
            doc /* The drone shall weigh at most 10 kg. */
            subject drone : Drone;
            attribute limit :> ISQ::mass = 10 [kg];
            require constraint { drone.mass <= limit }
        }
        requirement <'SYS-02'> quiet {
            doc /* The drone shall be quiet. */
            subject drone : Drone;
        }
    }

    package Claims {
        satisfy Requirements::maxMass by Design::light;
        satisfy Requirements::maxMass by Design::heavy;
        satisfy Requirements::maxMass by Design::sketch;
        satisfy Requirements::quiet by Design::light;
    }

    view requirements : GeneralView {
        expose Requirements::maxMass;
        expose Requirements::quiet;
        expose Design::light;
        expose Design::heavy;
        expose Design::sketch;
    }

    view matrix : GridView {
        expose Requirements::*;
        expose Design::*;
    }
}
