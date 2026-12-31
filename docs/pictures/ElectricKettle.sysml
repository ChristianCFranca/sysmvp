// The model behind the pictures of the README and of the Marketplace page: one electric kettle, seen
// through every view SysMVP draws. Open this folder in VS Code and run "SysMVP: Open Views".
package ElectricKettle {
    private import StandardViewDefinitions::*;
    private import ScalarValues::*;
    private import ISQ::*;
    private import SI::*;

    package Context {
        private import Definitions::Kettle;

        part def Person;

        concern waiting {
            doc /* Nobody wants to wait long for hot water. */
            subject kettle : Kettle;
            stakeholder user : Person;
        }
        concern boilingDry {
            doc /* A kettle left on can boil dry and start a fire. */
            subject kettle : Kettle;
            stakeholder user : Person;
        }
    }

    package Interfaces {
        item def Power;
        item def Water;
        item def Temperature;
        item def Command;
        item def Status;
        item def Sound;

        port def PowerPort { out item power : Power; }
        port def SensorPort { out item reading : Temperature; }
        port def ControlPort {
            in item command : Command;
            out item status : Status;
        }
        interface def ControlLink {
            end panelSide : ~ControlPort;
            end baseSide : ControlPort;
        }
    }

    package Definitions {
        private import Interfaces::*;

        part def Kettle {
            attribute boilTime : DurationValue;
            port mains : ~PowerPort;
            part panel : ControlPanel;
            part base : PowerBase;
            part jug : Jug;
        }
        part def GlassKettle :> Kettle;

        part def ControlPanel {
            port controls : ~ControlPort;
        }
        part def PowerBase {
            port mains : ~PowerPort;
            port controls : ControlPort;
            port socket : PowerPort;
            port reading : ~SensorPort;
        }
        part def Jug {
            attribute mass : MassValue default = 1.15 [kg];
            attribute wallTemperature : ThermodynamicTemperatureValue;
            port supply : ~PowerPort;
            port reading : SensorPort;
            part thermostat : Thermostat;
            part heater : Heater;
            part sensor : Sensor;
        }
        part def Thermostat {
            attribute delay : DurationValue default = 4 [s];
            port supply : ~PowerPort;
            port switched : PowerPort;
        }
        part def Heater {
            attribute power : PowerValue;
            port supply : ~PowerPort;
        }
        part def Sensor {
            port reading : SensorPort;
        }
    }

    package Design {
        private import Interfaces::*;
        private import Definitions::*;

        // How the parts are wired.
        part kettle : Kettle {
            bind mains = base.mains;
            interface controls : ControlLink connect panel.controls to base.controls;
            flow of Command from panel.controls.command to base.controls.command;
            flow of Status from base.controls.status to panel.controls.status;

            connect base.socket to jug.supply;
            flow of Power from base.socket.power to jug.supply.power;
            bind jug.supply = jug.thermostat.supply;
            connect jug.thermostat.switched to jug.heater.supply;
            flow of Power from jug.thermostat.switched.power to jug.heater.supply.power;

            bind jug.reading = jug.sensor.reading;
            connect jug.reading to base.reading;
            flow of Temperature from jug.reading.reading to base.reading.reading;
        }

        // The first one built, with the boiling time measured on it.
        part prototype : Kettle {
            attribute :>> boilTime = 150 [s];
        }
    }

    package Needs {
        private import Definitions::Kettle;

        requirement <'N-01'> boilQuickly {
            doc /* The user wants hot water without waiting for it. */
            subject kettle : Kettle;
            frame Context::waiting;
        }
        requirement <'N-02'> safeWhenForgotten {
            doc /* A forgotten kettle shall not be a danger. */
            subject kettle : Kettle;
            frame Context::boilingDry;
        }
        requirement <'N-03'> easyToLift {
            doc /* The user lifts the full jug with one hand. */
            subject kettle : Kettle;
        }
        requirement <'N-04'> easyToClean {
            doc /* The user cleans the jug without tools. */
            subject kettle : Kettle;
        }
    }

    package Specification {
        private import Definitions::*;

        requirement <'SYS-01'> boilTime {
            doc /* The kettle shall boil 1 l of water in at most 180 s. */
            subject kettle : Kettle;
            require constraint { kettle.boilTime <= 180 [s] }
        }
        requirement <'SYS-02'> autoShutOff {
            doc /* The kettle shall switch off within 5 s of boiling. */
            subject cutOff : Thermostat;
            require constraint { cutOff.delay <= 5 [s] }
        }
        requirement <'SYS-03'> wallTemperature {
            doc /* The outer wall of the jug shall stay below 330 K. */
            subject body : Jug;
            require constraint { body.wallTemperature <= 330 [K] }
        }
        requirement <'SYS-04'> jugMass {
            doc /* The empty jug shall weigh at most 1 kg. */
            subject body : Jug;
            require constraint { body.mass <= 1 [kg] }
        }
        requirement <'SYS-05'> cordLength {
            doc /* The mains cord shall be at least 0.75 m long. */
        }
    }

    package Tests {
        verification boilTest {
            objective { verify Specification::boilTime; }
        }
        verification shutOffTest {
            objective { verify Specification::autoShutOff; }
        }
        verification weighing {
            objective { verify Specification::jugMass; }
        }
    }

    package Traces {
        private import RequirementDerivation::*;
        private import Needs::*;
        private import Specification::*;
        private import Design::prototype;

        #derivation connection {
            end #original ::> boilQuickly;
            end #derive ::> boilTime;
        }
        #derivation connection {
            end #original ::> safeWhenForgotten;
            end #derive ::> autoShutOff;
            end #derive ::> wallTemperature;
        }
        #derivation connection {
            end #original ::> easyToLift;
            end #derive ::> jugMass;
        }
        satisfy boilTime by prototype;
        satisfy autoShutOff by prototype.jug.thermostat;
        satisfy wallTemperature by prototype.jug;
        satisfy jugMass by prototype.jug;
    }

    package UseCases {
        private import Context::*;
        private import Definitions::Kettle;

        use case def BoilWater {
            subject kettle : Kettle;
            actor user : Person;
            objective {
                doc /* The user has water at the chosen temperature, without watching the kettle. */
            }
        }
        use case def ChooseTemperature {
            subject kettle : Kettle;
            actor user : Person;
        }
        use case choose : ChooseTemperature;
        use case makeTea : BoilWater {
            include choose;
        }
    }

    package Behaviour {
        private import Interfaces::*;
        private import Context::Person;

        action def BoilWater {
            in item cold : Water;
            out item hot : Water;
            attribute keepWarm : Boolean;
            ref part user : Person;

            first start;
            then accept request : Command;
            then fork split;
                then heat;
                then measure;

            action heat {
                in item water : Water;
                in item reading : Temperature;
                out item heated : Water;
            }
            action measure {
                out item reading : Temperature;
            }
            bind heat.water = cold;
            flow measure.reading to heat.reading;
            bind hot = heat.heated;

            first heat then both;
            first measure then both;
            join both;
            then decide next;
                if keepWarm then holdTemperature;
                else switchOff;
            action holdTemperature;
            action switchOff;
            first holdTemperature then rejoin;
            first switchOff then rejoin;
            merge rejoin;
            then action ring send new Status() to user;
            then done;
        }

        item def Start;
        item def Stop;
        item def JugLifted;
        item def Boiled;
        action def Beep;
        action def CloseRelay;
        action def OpenRelay;

        state def KettleStates {
            attribute jugOnBase : Boolean;

            entry; then off;
            state off;
            state on parallel {
                entry action closeRelay : CloseRelay;
                exit action openRelay : OpenRelay;
                state water {
                    entry; then heating;
                    state heating;
                    state keepingWarm;
                    transition first heating accept Boiled then keepingWarm;
                }
                state display {
                    entry; then showingTemperature;
                    state showingTemperature;
                }
            }
            transition first off accept Start if jugOnBase do action beep : Beep then on;
            transition first on accept Stop then off;
            transition first on accept JugLifted then off;
            transition first on accept after 30 [min] then off;
        }
    }

    package Scenarios {
        private import Interfaces::*;
        private import Context::Person;
        private import Definitions::*;

        occurrence def BoilOnRequest {
            part user : Person {
                event occurrence startPressed;
                then event occurrence readyHeard;
            }
            part panel : ControlPanel {
                event occurrence pressSeen;
                then event occurrence startSent;
                then event occurrence heatingShown;
                then event occurrence readyShown;
                then event occurrence rung;
            }
            part base : PowerBase {
                port :>> controls {
                    event occurrence startReceived;
                    then event occurrence heatingReported;
                    then event occurrence readyReported;
                }
                port :>> socket {
                    event occurrence powerOn;
                    then event occurrence powerOff;
                }
                event occurrence boilingRead;
                first controls.startReceived then socket.powerOn;
                first boilingRead then socket.powerOff;
                first socket.powerOff then controls.readyReported;
            }
            part jug : Jug {
                event occurrence heatingStarted;
                then event occurrence boilingMeasured;
            }

            message press of Command from user.startPressed to panel.pressSeen;
            message start of Command from panel.startSent to base.controls.startReceived;
            message heat of Power from base.socket.powerOn to jug.heatingStarted;
            message heating of Status from base.controls.heatingReported to panel.heatingShown;
            message boiling of Temperature from jug.boilingMeasured to base.boilingRead;
            message ready of Status from base.controls.readyReported to panel.readyShown;
            message ring of Sound from panel.rung to user.readyHeard;
        }
    }

    package KettleViews {
        view structure : GeneralView {
            expose Definitions::*;
        }
        view requirements : GeneralView {
            expose Context::waiting;
            expose Needs::boilQuickly;
            expose Specification::boilTime;
            expose Design::prototype;
            expose Tests::boilTest;
        }
        view useCases : GeneralView {
            expose UseCases::*;
        }
        view wiring : InterconnectionView {
            expose Design::kettle;
        }
        view boilWater : ActionFlowView {
            expose Behaviour::BoilWater;
        }
        view modes : StateTransitionView {
            expose Behaviour::KettleStates;
        }
        view boilSequence : SequenceView {
            expose Scenarios::BoilOnRequest;
        }
        view whereFrom : GridView {
            expose Specification::*;
            expose Needs::*;
        }
        view whoSatisfies : GridView {
            expose Specification::*;
            expose Design::prototype;
        }
        view whatVerifies : GridView {
            expose Specification::*;
            expose Tests::*;
        }
        view requirementList : GridView {
            expose Specification::*;
            render Views::asElementTable {
                view Subject ordered :> columnView { expose Requirements::RequirementCheck::subj; }
            }
        }
    }
}
