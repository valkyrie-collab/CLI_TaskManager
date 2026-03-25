# What are the new things used and learnt

## Used of serde_json to store in json file function mainly used 
```rust
let mut tasks: Vec<Task> = serde_json::from_str(&mut contents).unwrap_or_else(|err| {
    Self::add_err_msg(Error::from(err), log_file);
    process::exit(1);
});

serde_json::to_writer_pretty(file, &tasks).unwrap_or_else(|err| {
    Self::add_err_msg(Error::from(err), log_file);
    process::exit(1); // write a list of Task to the file
});
```
## To write semicolon in rust 
```rust
for (i, (id, content, priority, accomplished)) in tasks.iter().enumerate() {
        let json = format!(
            r#"    {{
      "id": "{}",
      "content": "{}",
      "priority": "{}",
      "accomplished": {}
    }}"#,
            id, content, priority, accomplished
        );
```

# Properties that are need to add -:
### list of all task -l Done
### remove a specific task -r Done
### edit existing task -e Done
