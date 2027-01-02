package DependencyNames {
    doc /* The name of a dependency on its arrow: each form of `rel-name` (8.2.3.2, 8.2.3.3). */
    private import ModelingMetadata::*;
    private import StandardViewDefinitions::*;

    item def JpegStandard;
    item def ColorProfile;
    item def Picture;
    requirement def PictureFormat;
    use case def CapturePhoto;
    action def TakePicture;
    part def Camera;
    part def Lens;

    dependency formatFromStandard from PictureFormat to JpegStandard;
    dependency <'D-02'> from PictureFormat to ColorProfile;
    #refinement dependency <'D-03'> stepsOfCapture from TakePicture to CapturePhoto;
    #refinement dependency from TakePicture to PictureFormat;
    dependency TakePicture to Picture;

    // Between the same two elements, each name and each keyword keeps its own arrow.
    dependency 'sold together' from Camera to Lens;
    dependency opticalFit from Camera to Lens;
    dependency Camera to Lens;
    dependency Camera to Lens;
    #refinement dependency Camera to Lens;

    view trace : GeneralView {
        expose JpegStandard;
        expose ColorProfile;
        expose Picture;
        expose PictureFormat;
        expose CapturePhoto;
        expose TakePicture;
        expose Camera;
        expose Lens;
    }

    // The ends of one dependency that the same box lists are one arrow, with its name once.
    part def Shell {
        attribute thickness;
        attribute finish;
    }
    part def Grip;
    item def Alloy;
    dependency shellMaterial from Shell::thickness, Shell::finish to Alloy;
    dependency supplyContract from Shell, Grip to Alloy;

    view severalEnds : GeneralView {
        expose Shell;
        expose Shell::*;
        expose Grip;
        expose Alloy;
    }
}
