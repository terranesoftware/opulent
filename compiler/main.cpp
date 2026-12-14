#include <print>
#include <string_view>

int main(int argc, char* argv[]) {
    if (argc < 2) {
        std::println(R"(Usage: graphite <COMMAND>

Commands:
    build
    run
)");
        return 1;
    }

    std::string_view command = argv[1];
    if (command == "build") {
        std::println(stderr, "Not yet supported");
    }
    else if (command == "run") {
        std::println(stderr, "Not yet supported");
    }
}