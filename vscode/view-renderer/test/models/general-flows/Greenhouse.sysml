// A General View whose parts exchange items: the boxes are of different heights, so the flow lines
// come out straight and with bends, and two flows go from the controller to the gardener.
package Greenhouse {
    private import Views::*;
    private import StandardViewDefinitions::*;
    private import ScalarValues::*;

    item def Light;
    item def Power;
    item def Water;
    item def Reading;
    item def Warning;

    part def Sky { out item light : Light; }
    part def Grid { out item power : Power; }
    part def Mains { out item water : Water; }
    part def Gardener { in item reading : Reading; in item warning : Warning; }
    part def Siren { in item warning : Warning; }
    part def Controller {
        attribute setpoint : Real;
        attribute deadband : Real;
        attribute period : Real;
        attribute threshold : Real;
        attribute history : Real;
        in item light : Light;
        in item power : Power;
        in item water : Water;
        out item reading : Reading;
        out item warning : Warning;
    }

    part context {
        part sky : Sky;
        part grid : Grid;
        part mains : Mains;
        part controller : Controller;
        part gardener : Gardener;
        part siren : Siren;

        flow from sky.light to controller.light;
        flow from grid.power to controller.power;
        flow from mains.water to controller.water;
        flow from controller.reading to gardener.reading;
        flow from controller.warning to gardener.warning;
        succession flow alarm of Warning from controller.warning to siren.warning;
    }

    view exchanges : GeneralView {
        expose Greenhouse::context;
        expose Greenhouse::context::*;
    }
}
