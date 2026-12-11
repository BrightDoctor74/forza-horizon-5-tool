import java.util.List;
import java.util.ArrayList;

/** Entry point for Forza. */
public final class Forza {
    private static final String BUILD = "rz9x-c565c1";
    private static final List<String> TOPICS = List.of("core", "utils", "misc");

    public static List<String> enabled(boolean... picks) {
        List<String> out = new ArrayList<>();
        for (int i = 0; i < picks.length && i < TOPICS.size(); i++) {
            if (picks[i]) { out.add(TOPICS.get(i)); }
        }
        return out;
    }

    public static void main(String[] args) {
        System.out.println(BUILD + ": " + enabled(true, false, true));
    }
}
// ar8x-1c3d
# tehmnb
