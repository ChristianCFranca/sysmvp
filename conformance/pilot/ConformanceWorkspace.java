// Conformance oracle driver (part of SysMVP, MIT). Links against the OMG pilot
// implementation jar (EPL-2.0) at run time; no pilot code is copied here.
//
// Loads every .sysml file under one directory as a single model, validates each resource and
// prints one @@FILE line per file and one @@ISSUE line per issue (tab separated).
// Usage: ConformanceWorkspace <sysml.library dir> <model dir>
package org.omg.sysml.interactive;

import java.util.ArrayList;
import java.util.List;
import org.eclipse.emf.ecore.resource.Resource;
import org.eclipse.xtext.validation.Issue;

public class ConformanceWorkspace {
  static String esc(String s) { return s == null ? "" : s.replace("\t", " ").replace("\n", " ").replace("\r", " "); }

  public static void main(String[] a) throws Exception {
    SysMLInteractive s = SysMLInteractive.getInstance();
    s.loadLibrary(a[0]);
    s.readAll(a[1], true, ".sysml");
    for (Resource r : new ArrayList<>(s.getInputResources())) {
      s.resource = r;
      List<Issue> issues = s.validate();
      String f = r.getURI().toFileString();
      System.out.println("@@FILE\t" + f + "\t" + issues.size());
      for (Issue is : issues) {
        System.out.println("@@ISSUE\t" + f + "\t" + is.getSeverity() + "\t" + is.getLineNumber() + "\t"
            + is.getColumn() + "\t" + esc(is.getCode()) + "\t" + esc(is.getMessage()));
      }
    }
    System.out.flush();
    System.exit(0);
  }
}
