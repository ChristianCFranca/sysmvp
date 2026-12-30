// A General View whose parts exchange items: every flow line carries a triangle, and the boxes are
// of different heights, so lines come out straight, with a short jog and with a long one.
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
    part def Gardener { in item reading : Reading; }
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
        succession flow from controller.warning to siren.warning;
    }

    view exchanges : GeneralView {
        expose Greenhouse::context;
        expose Greenhouse::context::*;
    }
}
