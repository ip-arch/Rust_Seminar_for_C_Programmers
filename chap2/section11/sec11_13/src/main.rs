fn main() {
	let number = 3;
	let result = match number {
	    1 => {
	        println!("one");
	        10
	    }
	    2 => {
	        println!("two");
	        20
	    }
	    _ => {
	        println!("other");
	        0
	    }
	};
	
	println!("result = {}", result);
}