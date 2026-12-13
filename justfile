_list:
    @just --list

# Update the README from the crate documentation.
rdme *args:
    cargo rdme {{ args }}
