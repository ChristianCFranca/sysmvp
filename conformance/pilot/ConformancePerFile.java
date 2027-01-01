// Conformance oracle driver (part of SysMVP, MIT). Links against the OMG pilot
// implementation jar (EPL-2.0) at run time; no pilot code is copied here.
//
// Validates each listed .sysml file alone (one fresh resource per file, library shared) and
// prints one @@FILE line per file and one @@ISSUE line per issue (tab separated).
// Usage: ConformancePerFile <sysml.library dir> <file with one path per line>
package org.omg.sysml.interactive;

import java.nio.file.Files;
import java.nio.file.Paths;
import java.util.List;
import org.eclipse.xtext.validation.Issue;

public class ConformancePerFile {
  static String esc(String s) { return s == null ? "" : s.replace("\t", " ").replace("\n", " ").replace("\r", " "); }

  public static void main(String[] a) throws Exception {
    SysMLInteractive s = SysMLInteractive.getInstance();
    s.loadLibrary(a[0]);
    for (String f : Files.readAllLines(Paths.get(a[1]))) {
      if (f.isBlank()) continue;
      String text = Files.readString(Paths.get(f));
      s.next(".sysml");
      List<Issue> issues;
      try {
        s.parse(text);
        issues = s.validate();
      } catch (Exception e) {
        System.out.println("@@EXC\t" + f + "\t" + esc(e.toString()));
        s.removeResource();
        continue;
      }
      System.out.println("@@FILE\t" + f + "\t" + issues.size());
      for (Issue is : issues) {
        System.out.println("@@ISSUE\t" + f + "\t" + is.getSeverity() + "\t" + is.getLineNumber() + "\t"
            + is.getColumn() + "\t" + esc(is.getCode()) + "\t" + esc(is.getMessage()));
      }
      s.removeResource();
    }
    System.out.flush();
    System.exit(0);
  }
}
