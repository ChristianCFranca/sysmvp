library package SysMVPViewRenderings {
    doc /* Rendering choices for SysMVP relationship matrices. */

    abstract rendering asRelationshipMatrix :> Views::renderings;
    abstract rendering satisfactionLinks :> Views::renderings;
    abstract rendering verificationLinks :> Views::renderings;
    abstract rendering derivationLinks :> Views::renderings;
    abstract rendering sourceRows :> Views::renderings;
    abstract rendering targetRows :> Views::renderings;

    // Local patch (Christian): header labels and axes, combined with a matrix rendering.
    abstract rendering labelsByName :> Views::renderings;
    abstract rendering labelsById :> Views::renderings;
    abstract rendering labelsByIdAndName :> Views::renderings;
    abstract rendering axesByExpose :> Views::renderings;

    rendering asSatisfactionMatrix :> asRelationshipMatrix, satisfactionLinks, targetRows;
    rendering asVerificationMatrix :> asRelationshipMatrix, verificationLinks, targetRows;
    rendering asDerivationMatrix :> asRelationshipMatrix, derivationLinks, sourceRows;
}
