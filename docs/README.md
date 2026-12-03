## Dependencies

* Rust/Cargo
* Python 3.14
* Python libraries:
  1. PyQt6
  2. Sounddevice
  3. Numpy

## Usage

For now, use two terminals or one of the following methods:

**1. Using the interpreter**

``` shell
$ bash run.sh
```

**2. Make the script executable (once)** 

``` shell
$ chmod +x run.sh
$ ./run.sh
```

**3. Manual way** 

``` shell
$ cd serv && {./build/serv >/dev/null 2>&1 & sleep 1.5; ./build/client 127.0.0.1 4321}
```
## TODO

* Build client in Python (Flask) + HTML with JS: ``'/'`` is **index page with form**, ``'/api/request'`` is a **handler endpoint**. JS make request to handler endpoint, Python fetch this response and form message to server from JSON. Then Python proxy accepts result and redirect through handler endpoint JSON-message with text and wav audio if needed to browser
