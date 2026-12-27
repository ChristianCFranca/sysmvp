package CarCharging {
    private import StandardViewDefinitions::*;

    part def Driver;
    part def ElectricCar;
    part def ChargingNetwork;
    port def PlugPort;
    port def NetworkPort;
    part def ChargingStation {
        port plug : PlugPort;
        port network : NetworkPort;
    }

    item def PlugSignal;
    item def CardId;
    item def AuthorizationRequest;
    item def Authorization;
    item def Energy;
    item def MeterReading;
    item def StopRequest;
    item def Receipt;

    use case def ChargeCar {
        subject station : ChargingStation {
            port :>> plug {
                event occurrence plugDetected;
                then event occurrence powerOn;
                then event occurrence stopReceived;
            }
            port :>> network {
                event occurrence authorizationAsked;
                then event occurrence authorizationReceived;
                then event occurrence readingSent [0..*];
            }
            event occurrence cardRead;
            then event occurrence paymentTimeout [0..1];
            then event occurrence receiptPrinted;
            first plug.plugDetected then cardRead;
            first cardRead then network.authorizationAsked;
            first network.authorizationReceived then plug.powerOn;
            first plug.powerOn then network.readingSent;
            first plug.stopReceived then receiptPrinted;
        }
        actor driver : Driver {
            event occurrence cardShown;
            then event occurrence receiptTaken;
        }
        actor car : ElectricCar {
            event occurrence plugged;
            then event occurrence chargingStarted;
            then event occurrence batteryFull;
        }
        actor operator : ChargingNetwork {
            event occurrence requestReceived;
            then event occurrence accountApproved;
            then event occurrence readingStored [0..*];
        }
        objective {
            doc /* The driver leaves with a full battery and a receipt. */
        }
        message plugIn of PlugSignal
            from car.plugged to station.plug.plugDetected;
        message card of CardId
            from driver.cardShown to station.cardRead;
        message request of AuthorizationRequest
            from station.network.authorizationAsked to operator.requestReceived;
        message approval of Authorization
            from operator.accountApproved to station.network.authorizationReceived;
        message charge of Energy
            from station.plug.powerOn to car.chargingStarted;
        message meter of MeterReading [0..*]
            from station.network.readingSent to operator.readingStored;
        message stop of StopRequest
            from car.batteryFull to station.plug.stopReceived;
        message receipt of Receipt
            from station.receiptPrinted to driver.receiptTaken;
    }

    view chargeCarView : SequenceView {
        expose ChargeCar;
    }
}
