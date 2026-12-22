import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.xpath.XPathFactory;

/** Offline validation of the Maven Central publication descriptor. */
public final class PackagingTest {
    private PackagingTest() { }
    /** Validate pom metadata. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        var document = factory.newDocumentBuilder().parse(Path.of("java/pom.xml").toFile());
        var xpath = XPathFactory.newInstance().newXPath();
        for (String field : List.of("modelVersion", "groupId", "artifactId", "version", "name", "description", "url",
                "developers/developer/id", "developers/developer/name", "scm/connection", "scm/developerConnection", "scm/url"))
            if (xpath.evaluate("/project/" + field, document).isBlank()) throw new AssertionError("Missing " + field);
        if (!xpath.evaluate("/project/groupId", document).equals("com.ricemath")
            || !xpath.evaluate("/project/artifactId", document).equals("ricemath-helmholtz")
            || !xpath.evaluate("/project/url", document).equals("https://ricemath.com"))
            throw new AssertionError("Wrong Maven coordinates or URL");
        String cargo = Files.readString(Path.of("Cargo.toml"));
        var version = java.util.regex.Pattern.compile("(?m)^version = \"([^\"]+)\"$").matcher(cargo);
        if (!version.find() || !version.group(1).equals(xpath.evaluate("/project/version", document)))
            throw new AssertionError("Maven version differs from Cargo.toml");
        for (String license : List.of("MIT", "Apache-2.0"))
            if (xpath.evaluate("/project/licenses/license[name='" + license + "']/url", document).isBlank())
                throw new AssertionError("Missing license " + license);
        if (!xpath.evaluate("count(//dependencies/dependency)", document).equals("0"))
            throw new AssertionError("Java runtime must have no dependency");
        for (String plugin : List.of("maven-source-plugin", "maven-javadoc-plugin"))
            if (xpath.evaluate("/project/build/plugins/plugin[artifactId='" + plugin
                    + "']/executions/execution/goals/goal", document).isBlank())
                throw new AssertionError("Missing attached jar: " + plugin);
        System.out.println("Java pom: Central metadata, no dependencies, attached jars and Cargo version passed");
    }
}
