# Description
An application that cleans up the screenshots on my MacOS desktop (i.e. at `~/Desktop`).

# Operation
1. Iterate through all `Screenshot*.png` in `~/Desktop`
2. Generate a SHA1 hash for every matching file
3. Use a `hashmap<SHA1, Vec[Path]>` to store the results of (2)
4. Display the following in a terminal app:
- for each hashmap entry that has more than one Path in its Vec, show all PNG files in the Vec; use the PNG-displaying crate with the images shrunken to 100px by 100px;
- pause for user response and ask "Delete? Y/N/C"; allow the user a way to tag individual PNG files instead of having to delete all
- if the user response is Yes, write a bash-compatible string `rm "<Path>"` to a shell file in `/tmp`; write the Path as absolute, not relative
- if the user response is No, skip writing the `rm` command for those files
- if the user response is Cancel, terminate the hashmap entry loop
- clear the terminal and continue with the next hashmap entry
5. Clear the terminal app when done
6. Write the name of the temp script file to stdout

# Stack
Use Rust with these crates:
- clap for command line parsing
- something for displaying PNG files
- something for a terminal application

# Feature development
1. All of the UI and file manipulation except individual file tagging
2. Individual file tagging
