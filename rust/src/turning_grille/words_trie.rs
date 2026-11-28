use std::string::String;
use std::fs::read_to_string;
use core::str::Chars;
use super::NOT_CAPITAL_ENGLISH_LETTERS_RE;


const NUMBER_OF_LETTERS: usize = ('Z' as usize) - ('A' as usize) + 1;

struct TrieNode
{
    children: [Option<Box<Self>>; NUMBER_OF_LETTERS],
    word_end: bool
}

impl TrieNode
{
    const NONE: Option<Box<Self>> = None;
    
    #[inline]
    pub fn new() -> Self
    {
        Self
        {
            children: [Self::NONE; NUMBER_OF_LETTERS],
            word_end: false
        }
    }
    
    #[inline]
    pub fn get_or_create_child<'a>(&'a mut self, c: char) -> &'a mut Self
    {
        let i: usize = (c as usize) - ('A' as usize);
        self.children[i].get_or_insert_with(|| Box::new(TrieNode::new()))
    }
    
    #[inline]
    pub fn get_child<'a>(&'a self, c: char) -> Option<&'a Self>
    {
        let i: usize = (c as usize) - ('A' as usize);
        let child: &Option<Box<Self>> = &self.children[i];
        match child
        {
            Some(child) => Some(child.as_ref()),
            None => None
        }
    }
    
    #[inline]
    pub fn is_word_end(&self) -> bool
    {
        self.word_end
    }
    
    #[inline]
    pub fn set_word_end(&mut self)
    {
        self.word_end = true;
    }
}


pub struct WordsTrie
{
    root: TrieNode
}

impl WordsTrie
{
    pub fn new(words_file_path: &str) -> Self
    {
        let mut ret: Self = Self
        {
            root: TrieNode::new()
        };
        ret.load_words(words_file_path);
        ret
    }
    
    #[inline]
    pub fn count_words(&self, text: &str) -> usize
    {
        let mut iterators: Vec<Option<&TrieNode>> = vec![None; text.len() + 1];
        iterators[0] = Some(&self.root);
        
        let mut words: usize = 0;
        for c in text.chars()
        {
            let mut i: usize = 0;
            let mut j: usize = 0;
            
            while let Some(current_node) = iterators[i]
            {
                let next_iterator: Option<&TrieNode> = current_node.get_child(c);
                iterators[i] = None;
                i += 1;

                match next_iterator
                {
                    None =>
                    {
                        continue;
                    }
                    Some(next_node) =>
                    {
                        if next_node.is_word_end()
                        {
                            words += 1;
                        }
                    }
                }
                iterators[j] = next_iterator;
                j += 1;
            }
            iterators[j] = Some(&self.root);
        }
        words
    }

    fn load_words(&mut self, words_file_path: &str)
    {
        for line in read_to_string(words_file_path).unwrap().lines()
        {
            let word: String = line.to_uppercase();
            let word = NOT_CAPITAL_ENGLISH_LETTERS_RE.replace_all(&word, "");
            
            if word.chars().count() >= 3
            {
                Self::add_word(&mut self.root, word.chars());
            }
        }
    }
    
    fn add_word(parent: &mut TrieNode, mut ci: Chars)
    {
        let c: Option<char> = ci.next();
        let child: &mut TrieNode = match c
        {
            None =>
            {
                parent.set_word_end();
                return;
            }
            Some(c) =>
            {
                parent.get_or_create_child(c)
            }
        };
        Self::add_word(child, ci);
    }
}
