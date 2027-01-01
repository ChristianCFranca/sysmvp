package ActionFlowDetails {
    private import ScalarValues::*;
    private import StandardViewDefinitions::*;

    item def Payload;
    item def Command;
    item def Receipt;

    port def CommandPort {
        in item cmd : Command;
    }

    part def Receiver;

    action def BaseWork {
        in item input : Payload;
    }

    action def Pipeline :> BaseWork {
        in item :>> input;
        in items : Payload [0..*];
        in retries : Integer default = 1;
        inout cfg : Integer;
        out result : Receipt;
        in target : Receiver;
        port tx : ~CommandPort;
        attribute count : Integer := 0;
        part box {
            attribute temp : Real := 20.0;
        }

        action prepare {
            in item raw : Payload;
            inout localCfg : Integer;
            out item outPayload : Payload;
            out item cmd : Command;
        }

        action retry {
            in item data : Payload;
            out item outReceipt : Receipt;
        }

        bind input = prepare.raw;
        bind cfg = prepare.localCfg;
        bind retry.outReceipt = result;

        first start;
        then prepare;
        then send prepare.cmd to target;
        then send prepare.cmd via tx;
        then send prepare.cmd via tx to target;
        then assign count := count + 1;
        then assign box.temp := 37.5;
        then retry;
        first retry then retry;
        first retry then done;

        flow from prepare.outPayload to retry.data;
        flow of Payload from prepare.outPayload to retry.data;
        flow named of Payload from prepare.outPayload to retry.data;
        succession flow sf of Payload from prepare.outPayload to retry.data;
    }

    view details : ActionFlowView {
        expose Pipeline;
    }

    // Expressions longer than one line: what comes last, the receiver or the port, is still there.
    item def Reading {
        attribute temperature : Real;
        attribute pressure : Real;
        attribute humidity : Real;
    }

    action def Report {
        in groundStation : Receiver;
        in measuredTemperature : Real;
        attribute average : Real;
        port downlinkOfTheGroundStation;
        action sendReading send new Reading(temperature = measuredTemperature, pressure = 1.0, humidity = 0.5) to groundStation;
        then action relay send new Reading(measuredTemperature, 1.0, 0.5) via downlinkOfTheGroundStation to groundStation;
        then action await accept confirmationOfTheReading : Receipt via downlinkOfTheGroundStation;
        then assign average := (measuredTemperature + measuredTemperature + average) / 3.0;
    }

    view longExpressions : ActionFlowView {
        expose Report;
    }

    state def Reporting {
        in groundStation : Receiver;
        attribute average : Real;
        entry assign average := (average + average + average + average + average) / 5.0;
        do action report send new Reading(temperature = average, pressure = 1.0, humidity = 0.5) to groundStation;
        exit send new Reading(average, 1.0, 0.5) to groundStation;
    }

    view longSubactions : StateTransitionView {
        expose Reporting;
    }

    // The type of a flow and the payload it carries are told apart, with and without a name.
    flow def Transfer;

    action def Exchange {
        action source {
            out item sent : Payload;
        }
        action sink {
            in item received : Payload;
        }
        flow : Transfer from source.sent to sink.received;
        flow : Transfer of Payload from source.sent to sink.received;
        flow typed1 : Transfer from source.sent to sink.received;
        flow typed2 : Transfer of Payload from source.sent to sink.received;
        flow of Payload from source.sent to sink.received;
        succession flow : Transfer from source.sent to sink.received;
    }

    view flowLabels : ActionFlowView {
        expose Exchange;
    }
}
