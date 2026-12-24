// Grid View fixture that mixes relationships: one matrix asks where a requirement comes from, who
// satisfies it and what verifies it. `overview` groups its rows and columns by element type;
// `withExclusions` adds the requirements a design is stated not to satisfy.
package KettleOverview {
    private import StandardViewDefinitions::*;
    private import RequirementDerivation::*;
    private import ModelingMetadata::*;
    private import ISQ::*;
    private import SI::*;

    package Specification {
        requirement <'SYS-01'> heaterPower {
            subject heating : Heater;
            require constraint { heating.power >= 2000 [W] }
        }
        requirement <'SYS-02'> autoShutOff {
            subject cutOff : Thermostat;
            require constraint { cutOff.delay <= 5 [s] }
        }
        requirement <'SYS-03'> wallTemperature {
            subject casing : Shell;
            require constraint { casing.outerTemperature <= 330 [K] }
        }
        requirement <'SYS-04'> noiseLimit;
        action heat;
        action switchOff;

        package Exclusions {
            requirement <'SYS-05'> cordless;
            requirement <'SYS-06'> campingSupply {
                subject heating : Heater;
                require constraint { heating.power <= 1500 [W] }
            }
            requirement <'SYS-07'> householdSupply {
                subject heating : Heater;
                require constraint { heating.power <= 3000 [W] }
            }
        }
    }

    part def Heater { attribute power : PowerValue; }
    part def Thermostat { attribute delay : DurationValue; }
    part def Shell { attribute outerTemperature : ThermodynamicTemperatureValue; }

    package Context {
        requirement <'N-01'> boilQuickly;
        requirement <'N-02'> safeToTouch;
        requirement <'N-03'> quiet;
        part heater : Heater { :>> power = 1800 [W]; }
        part thermostat : Thermostat { :>> delay = 4 [s]; }
        part shell : Shell;
        use case boilWater;
        verification powerTest {
            objective { verify Specification::heaterPower; }
        }
        verification shutOffTest {
            objective { verify Specification::autoShutOff; }
        }
    }

    package Traces {
        private import Specification::*;
        private import Specification::Exclusions::*;
        private import Context::*;

        #derivation connection {
            end #original ::> boilQuickly;
            end #derive ::> heaterPower;
        }
        #derivation connection {
            end #original ::> safeToTouch;
            end #derive ::> autoShutOff;
            end #derive ::> wallTemperature;
        }
        #refinement dependency heaterPower to boilQuickly;
        #refinement dependency heat to boilWater;
        satisfy heaterPower by heater;
        satisfy autoShutOff by thermostat;
        satisfy wallTemperature by shell;
        allocate heat to heater;
        allocate switchOff to thermostat;

        not satisfy cordless by heater;
        not satisfy campingSupply by heater;
        not satisfy householdSupply by heater;
    }

    view overview : GridView {
        expose Specification::*;
        expose Context::*;
    }
    view withExclusions : GridView {
        expose Specification::**;
        expose Context::*;
    }
}
