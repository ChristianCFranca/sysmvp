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
}
