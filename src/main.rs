use std::io;

const NULL: u8 = 0b000; // empty square
const P: u8 = 0b001; // pawn
const KN: u8 = 0b010; // knight
const B: u8 = 0b011; // bishop
const R: u8 = 0b100; // and he sacrified the rook
const Q: u8 = 0b101; // queen
const K: u8 = 0b110; // king
const W: u8 = 0b0000; //color white
const BC: u8 = 0b1000; // color black

// a black knight is 0b1010 or KNIGHT | BLACK

struct ChessBoard{
    piece_list: [u8; 64],
    current_turn : bool, // false : white , true black
}

fn setup_board(board:&mut ChessBoard){
     // 0 is A1
     board.piece_list = [
        R|W , KN|W , B|W , Q|W , K|W , B|W , KN|W , R|W,
        P|W , P|W  , P|W , P|W , P|W , P|W , P|W ,  P|W,
        NULL, NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,
        NULL, NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,
        NULL, NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,
        NULL, NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,NULL ,
        P|BC , P|BC , P|BC , P|BC , P|BC , P|BC , P|BC ,  P|BC,
        R|BC , KN|BC , B|BC , Q|BC , K|BC , B|BC , KN|BC , R|BC,

     ]
}

fn draw_board(board:&ChessBoard){
    for (y ,row) in board.piece_list.chunks(8).enumerate().rev() {
        for (x,&i) in row.iter().enumerate(){
            let color:String = if (x + y) % 2 == 0{
                String::from("\x1b[48;2;118;150;86m")
            } else {
                String::from("\x1b[48;2;238;238;210m")
            };
            print!("{}{}\x1b[0m",color,
            match i {
                NULL => String::from(" "),
                p if p == (P|W) => String::from("♙"),
                p if p == (KN|W) => String::from("♘"),
                p if p == (B|W) => String::from("♗"),
                p if p == (R|W) => String::from("♖"),
                p if p == (Q|W) => String::from("♕"),
                p if p == (K|W) => String::from("♔"),

                p if p == (P|BC) => String::from("♟"),
                p if p == (KN|BC) => String::from("♞"),
                p if p == (B|BC) => String::from("♝"),
                p if p == (R|BC) => String::from("♜"),
                p if p == (Q|BC) => String::from("♛"),
                p if p == (K|BC) => String::from("♚"),


                _ => String::from("NO"),
            }
        )
        }print!("{}\n",y + 1)
    }
    println!("abcdefgh")
}


/* Go function
func Square(pos string) square {
	if len(pos) != 2 {
		return square{-1, -1} // invalid
	}

	file := pos[0] // 'a'..'h'
	rank := pos[1] // '1'..'8'

	x := int(file - 'a')
	y := 8 - int(rank-'0')

	return square{x, y}
}
    Pos := sq.Xpos + (8*sq.Ypos)
 */
fn case_to_index(case: Option<&str>) -> Result<u8, String> {
    let case_str = match case {
        Some(s) => s,
        None => return Err(String::from("No case provided")),
    };

    if case_str.chars().count() != 2 {
        return Err(String::from("Invalid case length, must be 2 characters"));
    }
    // Extract file and rank safely
    let mut chars = case_str.chars();
    let file = chars.next().unwrap(); // 'a'..'h'
    let rank = chars.next().unwrap(); // '1'..'8'

    if !('a'..='h').contains(&file) || !('1'..='8').contains(&rank) {
        return  Err(String::from("invalid case , must be in the shap (a-h)(1-8) like e4"));
    }
    let x: u8 = file as u8 - 'a' as u8; // transform c int u8(2)
    let y: u8 = rank as u8 - '1' as u8; // transform '5' into u8(5)
    Ok(x + (8 * y))
}

fn pawn_move(board:&mut ChessBoard,index:usize) -> Vec<(u8,u8)>{
        let mut legal = vec![(255,255)];
        if board.piece_list[index] & BC == 0b1000{

            if board.piece_list[index - 9] & BC != 0b1000{//there is a white piece in diagonal bottom left
                if index % 8 != 0{// a piece on the left can not a capute a piece to his left , beacause else it owerflow to a piece of the right
                      legal.append(&mut vec![(index as u8 ,index as u8 - 9)])
                }
            }
            if board.piece_list[index - 7] & BC != 0b1000{
                if index % 8 != 7{
                      legal.append(&mut vec![(index as u8 ,index as u8 - 7)])
                }
            }
            if index > 47 && index < 56{ // first row for black
                legal.append(&mut vec![(index as u8 ,index as u8 - 8)]);
                if board.piece_list[index - 16] == NULL{
                    legal.append(&mut vec![(index as u8, index as u8 - 16)]);
                }
            }else {
                if board.piece_list[index - 8] == NULL{
                    legal.append(&mut vec![(index as u8 ,index as u8 - 8)])
                }
            }
        }else{

            if board.piece_list[index + 7] & BC == 0b1000{
                if index % 8 != 0{// a piece on the left can not a capute a piece to his left , beacause else it owerflow to a piece of the right
                      legal.append(&mut vec![(index as u8 ,index as u8 + 7)]);
                }
            }
            if board.piece_list[index + 9] & BC == 0b1000{
                if index % 8 != 7{
                      legal.append(&mut vec![(index as u8 ,index as u8 + 9)])
                }
            }

             if index > 7 && index < 16{ // first row for whitz
                legal.append(&mut vec![(index as u8 ,index as u8 + 8)]);

                if board.piece_list[index + 16] == NULL{
                        legal.append(&mut vec![(index as u8, index as u8 + 16)]);
                }
            }else {
                if board.piece_list[index + 8] == NULL{
                    legal.append(&mut vec![(index as u8 ,index as u8 + 8)])
                }
            }
        }
        legal
}

fn knight_move(index: usize) -> Vec<(u8,u8)>{
    let mut legal = vec![(255,255)];
    /*
          M A
         G   B
           N
         F   C
          E D
*/
    if index < 48{ // the knight can't move up if it is on the two last row
        if index % 8 != 7{
            legal.append(&mut vec![(index as u8, index as u8 + 17)]); //knight A move
        }
        if index % 8 != 0{
            legal.append(&mut vec![(index as u8, index as u8 + 15)]); //knight M move
        }
    }
    if index > 15{ // the knight can't move down if it is on the two first row
        if index % 8 != 7{
            legal.append(&mut vec![(index as u8, index as u8 - 15 )]); //knight D move
        }
        if index % 8 != 0{
            legal.append(&mut vec![(index as u8, index as u8  - 17 )]); //knight M move
        }
    }

    if index < 56{ // the knight can't move up if it is on the last row
        if index % 8 < 6{
            legal.append(&mut vec![(index as u8, index as u8 + 10 )]); //knight B move
        }
        if index % 8 > 1{
            legal.append(&mut vec![(index as u8, index as u8  + 6 )]); //knight G move
        }
    }


    if index > 7{ // the knight can't move down if it is on the first row
        if index % 8 < 6{
            legal.append(&mut vec![(index as u8, index as u8  - 6 )]); //knight C move
        }
        if index % 8 > 1{
            legal.append(&mut vec![(index as u8, index as u8  - 10 )]); //knight F move
        }
    }

    legal

}

fn get_all_legal_move(board : &mut ChessBoard) -> Vec<(u8,u8)>{
    let mut legal = vec![(255,255)];
    for i in 0..board.piece_list.len(){
        let piece = board.piece_list[i];
        match piece & 0b111{
            P => legal.append(&mut pawn_move(board, i)),
            KN => legal.append(&mut knight_move(i)),
            _ => for x in 0..63{ // default case
                    legal.append(&mut vec![(i as u8 ,x as u8)]);
                }
        }
    }
    legal
}
fn check_move(board : &mut ChessBoard,start_square:u8 , end_square:u8) -> bool{
    // board.piece_list[start_square as usize] & BC != 0b1000 if the piece is white
    // board.piece_list[start_square as usize] & BC == 0b1000 if the piece is black
    // board.piece_list[start_square as usize] == 0 if the piece is blank
    // board.piece_list[end_square as usize] & BC == 0b1000 if the end_square is black
    // board.piece_list[end_square as usize] & BC != 0b1000 if the end_square is white
    // board.piece_list[end_square as usize] == 0b1000 if the end_square is blank

    if board.piece_list[start_square as usize] == 0 {return false;}

    // ((piece_white and turn_white) and (end_blank or end_black)) or ((piece_black and turn_black) and (end_blank,end_white))
   ((board.piece_list[start_square as usize] & BC != 0b1000 && !board.current_turn)
    && ((board.piece_list[end_square as usize] == 0) || board.piece_list[end_square as usize] & BC == 0b1000))
    || ((board.piece_list[start_square as usize] & BC == 0b1000 && board.current_turn)
    && ((board.piece_list[end_square as usize] == 0) || board.piece_list[end_square as usize] & BC != 0b1000))
}

fn move_piece(board : &mut ChessBoard,start_square:u8 , end_square:u8) -> Result<String , String>{
    if check_move(board, start_square, end_square) && get_all_legal_move(board).iter().any(|&m| m == (start_square , end_square)){
        let index = start_square as usize;
        let in_square = board.piece_list[index];
        board.piece_list[index] = NULL;
        let index = end_square as usize;
        board.piece_list[index] = in_square;
        board.current_turn = !board.current_turn;
        return Ok(String::from("legal move"));
    }
    Err(String::from("none legal move"))
}
fn main(){
    let mut my_chess_board = ChessBoard{
        piece_list: [0; 64],
        current_turn : false,
    };
    setup_board(&mut my_chess_board);
    'mainLoop: loop {
        draw_board(&my_chess_board);
        loop{
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            let input = input.trim();
            if input == "quit" {
                break 'mainLoop;
            }

            let mut coords = input.split_whitespace();

            let start: Option<&str> = coords.next();
            let end: Option<&str> = coords.next();

            let start_case: u8 = match case_to_index(start) {
                Ok(index) => index,
                Err(error) => {
                    println!("Erreur : {}", error);
                    continue;
                }
            };

            let end_case: u8  = match case_to_index(end){
                Ok(index) => index,
                Err(error) => {
                    println!("Erreur : {}", error);
                    continue;
                }
            };

            let is_legal:Result<String, String>  = move_piece(&mut my_chess_board, start_case, end_case);
            match is_legal{
                Ok(_) => break,
                Err(error) => {
                    println!("{}", error);
                    continue;
                }
            };
        }
    }
}
