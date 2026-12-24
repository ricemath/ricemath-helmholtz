package com.ricemath.helmholtz;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.lang.reflect.Array;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

final class Native {
    private Native() { }
    private record Field(String name, String type, long offset) { }
    private record Schema(MemoryLayout layout, List<Field> fields) { }
    private static final Map<Class<?>, Schema> SCHEMAS = new HashMap<>();
    private static final Map<String, Class<?>> CLASSES = new HashMap<>();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final Linker LINKER = Linker.nativeLinker();
    static final MemoryLayout DETAIL = MemoryLayout.sequenceLayout(208, ValueLayout.JAVA_BYTE)
        .withByteAlignment(8);

    // Lookup and handles keep the shared library open, never a call's native memory.
    private static final class Library {
        static final SymbolLookup LOOKUP = load();
        @SuppressWarnings("restricted") // Paths are loaded into the library lifetime arena.
        private static SymbolLookup load() {
            String file = System.mapLibraryName("ricemath_helmholtz_capi");
            List<String> failures = new ArrayList<>();
            String property = System.getProperty("ricemath.helmholtz.lib");
            String environment = System.getenv("RICEMATH_HELMHOLTZ_LIB");
            for (String value : new String[]{property, environment}) {
                if (value == null || value.isBlank()) continue;
                try { return SymbolLookup.libraryLookup(Path.of(value), Arena.global()); }
                catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e.toString()); }
            }
            String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
            os = os.contains("mac") || os.contains("darwin") ? "macos"
                : os.startsWith("windows") ? "windows" : os.contains("linux") ? "linux"
                : os.replaceAll("[^a-z0-9]", "");
            String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
            arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
            String platform = os + "-" + arch;
            for (String resource : new String[]{"/native/" + platform + "/" + file,
                                                "/com/ricemath/helmholtz/native/" + platform + "/" + file,
                                                "/com/ricemath/helmholtz/native/" + file}) {
                try (var input = Native.class.getResourceAsStream(resource)) {
                    if (input == null) continue;
                    return extract(input, file);
                } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) {
                    failures.add(e.toString());
                }
            }
            try { return SymbolLookup.libraryLookup(file, Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e.toString()); }
            for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
                try { return SymbolLookup.libraryLookup(Path.of(directory, file), Arena.global()); }
                catch (IllegalArgumentException | UnsatisfiedLinkError e) { failures.add(e.toString()); }
            }
            throw new UnsatisfiedLinkError("Cannot load platform " + platform + ": " + file
                + "; set -Dricemath.helmholtz.lib=/path/" + file
                + " or RICEMATH_HELMHOLTZ_LIB. " + String.join("; ", failures));
        }

        @SuppressWarnings("restricted") // The shared arena closes before the extracted file is deleted.
        private static SymbolLookup extract(java.io.InputStream input, String file) throws IOException {
            var permissions = java.nio.file.attribute.PosixFilePermissions.asFileAttribute(
                java.nio.file.attribute.PosixFilePermissions.fromString("rwx------"));
            Path directory = java.nio.file.FileSystems.getDefault().supportedFileAttributeViews().contains("posix")
                ? Files.createTempDirectory("ricemath-helmholtz-", permissions)
                : Files.createTempDirectory("ricemath-helmholtz-");
            Path extracted = directory.resolve(file);
            Arena arena = Arena.ofShared();
            boolean loaded = false;
            try {
                Files.copy(input, extracted);
                SymbolLookup lookup = SymbolLookup.libraryLookup(extracted, arena);
                Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                    arena.close();
                    try {
                        Files.deleteIfExists(extracted);
                        Files.deleteIfExists(directory);
                    } catch (IOException e) {
                        // Last resort for a file held briefly by another process on Windows.
                        directory.toFile().deleteOnExit();
                        extracted.toFile().deleteOnExit();
                    }
                }, "ricemath-helmholtz-cleanup"));
                loaded = true;
                return lookup;
            } finally {
                if (!loaded) {
                    arena.close();
                    Files.deleteIfExists(extracted);
                    Files.deleteIfExists(directory);
                }
            }
        }
    }

    static void define(Class<?> kind, String fields) {
        List<MemoryLayout> parts = new ArrayList<>();
        List<Field> entries = new ArrayList<>();
        long offset = 0;
        long alignment = 1;
        for (String field : fields.split(";")) {
            int space = field.lastIndexOf(' ');
            String t = field.substring(0, space);
            String name = camel(field.substring(space + 1));
            MemoryLayout layout = type(t);
            long padding = (layout.byteAlignment() - offset % layout.byteAlignment()) % layout.byteAlignment();
            if (padding != 0) parts.add(MemoryLayout.paddingLayout(padding));
            offset += padding;
            entries.add(new Field(name, t, offset));
            parts.add(layout);
            offset += layout.byteSize();
            alignment = Math.max(alignment, layout.byteAlignment());
        }
        long padding = (alignment - offset % alignment) % alignment;
        if (padding != 0) parts.add(MemoryLayout.paddingLayout(padding));
        SCHEMAS.put(kind, new Schema(MemoryLayout.structLayout(parts.toArray(MemoryLayout[]::new)), List.copyOf(entries)));
        String simple = kind.getSimpleName();
        CLASSES.put("rm_helmholtz_" + simple.replaceAll("([A-Z]+)([A-Z][a-z])", "$1_$2").replaceAll("([a-z0-9])([A-Z])", "$1_$2").toLowerCase(java.util.Locale.ROOT), kind);
    }

    private static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') { upper = true; continue; }
            result.append(upper ? Character.toUpperCase(c) : c);
            upper = false;
        }
        return result.toString();
    }

    static MemoryLayout type(String t) {
        if (t.contains("*")) return ValueLayout.ADDRESS;
        return switch (t) {
            case "double" -> ValueLayout.JAVA_DOUBLE;
            case "float" -> ValueLayout.JAVA_FLOAT;
            case "int32_t", "uint32_t" -> ValueLayout.JAVA_INT;
            case "uint64_t" -> ValueLayout.JAVA_LONG;
            case "size_t" -> LINKER.canonicalLayouts().get("size_t");
            default -> {
                Class<?> c = CLASSES.get(t);
                if (c == null) throw new IllegalArgumentException("Unknown native type " + t);
                yield SCHEMAS.get(c).layout();
            }
        };
    }

    private static Object access(Object value, String name) throws ReflectiveOperationException {
        return value.getClass().getMethod(name).invoke(value);
    }

    private static MemorySegment write(Arena arena, Object value) throws ReflectiveOperationException {
        if (value == null) throw new NullPointerException("Native input");
        if (value instanceof MemorySegment segment) return segment;
        if (value.getClass().isArray()) {
            int length = Array.getLength(value);
            Class<?> component = value.getClass().componentType();
            MemoryLayout layout = component == double.class ? ValueLayout.JAVA_DOUBLE
                : component == float.class ? ValueLayout.JAVA_FLOAT : SCHEMAS.get(component).layout();
            // Even empty arrays have a valid pointer for APIs whose slices are required.
            MemorySegment memory = arena.allocate(Math.max(1, length) * layout.byteSize(), layout.byteAlignment());
            for (int i = 0; i < length; i++) put(arena, memory.asSlice(i * layout.byteSize()), Array.get(value, i));
            return memory;
        }
        MemorySegment memory = arena.allocate(SCHEMAS.get(value.getClass()).layout());
        put(arena, memory, value);
        return memory;
    }

    private static void put(Arena arena, MemorySegment target, Object value) throws ReflectiveOperationException {
        if (value instanceof Double n) { target.set(ValueLayout.JAVA_DOUBLE, 0, n); return; }
        if (value instanceof Float n) { target.set(ValueLayout.JAVA_FLOAT, 0, n); return; }
        for (Field f : SCHEMAS.get(value.getClass()).fields()) {
            MemorySegment at = target.asSlice(f.offset());
            if (f.name().endsWith("Len")) {
                Object array = access(value, f.name().substring(0, f.name().length() - 3));
                setSize(at, Array.getLength(array));
                continue;
            }
            Object item = access(value, f.name());
            if (f.type().contains("*")) at.set(ValueLayout.ADDRESS, 0, write(arena, item));
            else switch (f.type()) {
                case "double" -> at.set(ValueLayout.JAVA_DOUBLE, 0, (Double) item);
                case "float" -> at.set(ValueLayout.JAVA_FLOAT, 0, (Float) item);
                case "uint32_t", "int32_t" -> at.set(ValueLayout.JAVA_INT, 0, (Integer) item);
                default -> put(arena, at, item);
            }
        }
    }

    private static void setSize(MemorySegment at, int n) {
        if (type("size_t").byteSize() == 8) at.set(ValueLayout.JAVA_LONG, 0, (long) n);
        else at.set(ValueLayout.JAVA_INT, 0, n);
    }

    static Object read(Class<?> kind, MemorySegment memory) {
        try {
            RecordComponent[] components = kind.getRecordComponents();
            Object[] values = new Object[components.length];
            Class<?>[] types = new Class<?>[components.length];
            for (int i = 0; i < components.length; i++) {
                var component = components[i];
                types[i] = component.getType();
                Field f = SCHEMAS.get(kind).fields().stream().filter(x -> x.name().equals(component.getName()))
                    .findFirst().orElseThrow();
                MemorySegment at = memory.asSlice(f.offset());
                values[i] = switch (f.type()) {
                    case "double" -> at.get(ValueLayout.JAVA_DOUBLE, 0);
                    case "float" -> at.get(ValueLayout.JAVA_FLOAT, 0);
                    case "int32_t", "uint32_t" -> at.get(ValueLayout.JAVA_INT, 0);
                    default -> read(types[i], at);
                };
            }
            return kind.getDeclaredConstructor(types).newInstance(values);
        } catch (ReflectiveOperationException e) { throw new IllegalStateException(e); }
    }

    // The signature includes the result pointer and trailing error detail pointer.
    // Insert both into their C positions; no call memory escapes the confined arena.
    static <T> T result(Class<T> kind, String name, String signature, int resultIndex, Object... inputs) {
        try (var arena = Arena.ofConfined()) {
            MemoryLayout[] layouts = java.util.Arrays.stream(signature.split(";"))
                .map(Native::type).toArray(MemoryLayout[]::new);
            MemorySegment result = arena.allocate(SCHEMAS.get(kind).layout());
            Object[] values = new Object[inputs.length + 2];
            System.arraycopy(inputs, 0, values, 0, resultIndex);
            values[resultIndex] = result;
            System.arraycopy(inputs, resultIndex, values, resultIndex + 1, inputs.length - resultIndex);
            values[values.length - 1] = arena.allocate(DETAIL);
            call(arena, name, layouts, values);
            return kind.cast(read(kind, result));
        }
    }

    @SuppressWarnings("restricted") // Signatures come from the C header; all pointer storage is call-scoped.
    static void call(Arena arena, String name, MemoryLayout[] layouts, Object[] values) {
        try {
            // Shared n arrays must match before C is allowed to read them.
            int n = -1;
            for (Object value : values) {
                if (value instanceof double[] a) { n = a.length; break; }
                if (value instanceof float[] a) { n = a.length; break; }
            }
            if (name.contains("reducing_") || name.contains("mixture_") || name.contains("departure")) {
                for (Object value : values) {
                    if (value instanceof Helmholtz.PureCritical[] a && a.length != n
                        || value instanceof Helmholtz.PureCriticalF32[] b && b.length != n
                        || value instanceof Helmholtz.Component[] c && c.length != n
                        || value instanceof Helmholtz.ComponentF32[] d && d.length != n
                        || value instanceof double[] e && e.length != n
                        || value instanceof float[] f && f.length != n) {
                        throw new IllegalArgumentException("Composition and derivative array lengths must agree");
                    }
                }
            }
            Object[] nativeArgs = values.clone();
            for (int i = 0; i < values.length; i++) {
                if (layouts[i] instanceof java.lang.foreign.AddressLayout) nativeArgs[i] = write(arena, values[i]);
                else if (layouts[i].equals(type("size_t")) && values[i] instanceof Integer v
                         && layouts[i].byteSize() == 8) nativeArgs[i] = v.longValue();
            }
            MethodHandle handle = HANDLES.computeIfAbsent(name,
                key -> LINKER.downcallHandle(Library.LOOKUP.find(key).orElseThrow(),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts)));
            int code = (Integer) handle.invokeWithArguments(nativeArgs);
            MemorySegment detail = (MemorySegment) values[values.length - 1];
            if (code != 0) throw new HelmholtzException(code, detail);
            for (int i = 0; i < values.length; i++) {
                // C writes derivative slices; copy them back only after a successful call.
                boolean writable = name.contains("reducing_") ? i == 5 || i == 6
                    : name.contains("mixture_") ? i == 6 || i == 7
                    : name.contains("departure") && i == 6;
                if (!writable) continue;
                if (values[i] instanceof double[] a) for (int k = 0; k < a.length; k++)
                    a[k] = ((MemorySegment) nativeArgs[i]).getAtIndex(ValueLayout.JAVA_DOUBLE, k);
                if (values[i] instanceof float[] a) for (int k = 0; k < a.length; k++)
                    a[k] = ((MemorySegment) nativeArgs[i]).getAtIndex(ValueLayout.JAVA_FLOAT, k);
            }
        } catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("Native call " + name, e); }
    }

    @SuppressWarnings("restricted") // This diagnostic export accepts and returns only an int32_t.
    static HelmholtzException.Kind kind(int code) {
        try {
            MethodHandle handle = HANDLES.computeIfAbsent("rm_helmholtz_error_kind",
                key -> LINKER.downcallHandle(Library.LOOKUP.find(key).orElseThrow(),
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT)));
            return HelmholtzException.Kind.fromCode((int) handle.invokeExact(code));
        } catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException(e); }
    }

    static String version() { return string("rm_helmholtz_version"); }
    static String noteText(int note) { return string("rm_helmholtz_note_text", note); }
    static String kindName(int code) { return string("rm_helmholtz_error_kind_name", code); }
    @SuppressWarnings("restricted") // The C contract returns static, terminated strings.
    private static String string(String name, Object... args) {
        try {
            MemoryLayout[] layouts = args.length == 0 ? new MemoryLayout[0] : new MemoryLayout[]{ValueLayout.JAVA_INT};
            var handle = HANDLES.computeIfAbsent(name,
                key -> LINKER.downcallHandle(Library.LOOKUP.find(key).orElseThrow(),
                    FunctionDescriptor.of(ValueLayout.ADDRESS, layouts)));
            return ((MemorySegment) handle.invokeWithArguments(args)).reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException(e); }
    }
}
